import { useEffect, useMemo, useRef, useState, type ClipboardEvent, type MouseEvent } from "react";
import { useTranslation } from "react-i18next";
import { isPlaylistUrl, normalizeDownloadUrl, normalizeUrls, splitRawUrls } from "@/lib/downloadUrl";
import { useDownloadStore } from "@/stores/downloadStore";
import { useSettingsStore } from "@/stores/settingsStore";
import { getTaskStatusLabel, isRetryableStatus, isRunningStatus } from "@/lib/taskStatus";
import type { DownloadTask, TaskStatus } from "@/types/download";
import clearIcon from "@/assets/icons/clear.svg";

type ContextAction = "pause" | "retry" | "open_dir" | "copy_link" | "copy_log" | "delete";

type ContextMenuState = {
  x: number;
  y: number;
  taskId: string;
} | null;

const STATUS_TAG_CLASS_MAP: Record<TaskStatus, string> = {
  queued: "status-queued",
  fetching_meta: "status-fetching",
  downloading: "status-downloading",
  post_processing: "status-post",
  done: "status-done",
  failed: "status-failed",
  canceled: "status-canceled",
};

function statusTagClass(status: TaskStatus): string {
  return STATUS_TAG_CLASS_MAP[status];
}

export function DownloadPage() {
  const { t, i18n } = useTranslation();
  const [rawUrl, setRawUrl] = useState("");
  const [listLimitError, setListLimitError] = useState("");
  const [toastText, setToastText] = useState("");
  const [failedLogDialog, setFailedLogDialog] = useState<{ taskId: string; log: string } | null>(null);
  const [contextMenu, setContextMenu] = useState<ContextMenuState>(null);
  const [deleteDialogTaskId, setDeleteDialogTaskId] = useState<string | null>(null);
  const [deleteFileChecked, setDeleteFileChecked] = useState(false);
  const urlInputRef = useRef<HTMLTextAreaElement | null>(null);

  const { tasks, isSubmitting, enqueueDownloads, cancelTask, retryTask, openDownloadDir, deleteTask, clearTasks, getTaskLog } =
    useDownloadStore();
  const { settings, setPreferAudioOnly, saveToBackend, ensureDownloadDirAuthorized } = useSettingsStore();

  const allTasks = useMemo(() => Object.values(tasks).sort((a, b) => b.createdAt - a.createdAt), [tasks]);

  useEffect(() => {
    const closeMenu = () => setContextMenu(null);
    window.addEventListener("click", closeMenu);
    return () => window.removeEventListener("click", closeMenu);
  }, []);

  useEffect(() => {
    resizeUrlInput();
  }, [rawUrl]);

  useEffect(() => {
    if (!toastText) return;
    const timer = window.setTimeout(() => setToastText(""), 1800);
    return () => window.clearTimeout(timer);
  }, [toastText]);

  const onPasteUrl = (event: ClipboardEvent<HTMLTextAreaElement>) => {
    const pasted = event.clipboardData.getData("text");
    if (!pasted) return;
    event.preventDefault();
    const normalized = normalizeUrls(pasted);
    setRawUrl((prev) => (prev.trim() ? `${prev.trim()}\n${normalized}` : normalized));
    requestAnimationFrame(resizeUrlInput);
  };

  const resizeUrlInput = () => {
    const el = urlInputRef.current;
    if (!el) return;
    el.style.height = "auto";
    const lineHeight = 20;
    const maxHeight = lineHeight * 5;
    el.style.height = `${Math.min(el.scrollHeight, maxHeight)}px`;
    el.style.overflowY = el.scrollHeight > maxHeight ? "scroll" : "hidden";
  };

  const copyText = async (text: string): Promise<boolean> => {
    try {
      await navigator.clipboard.writeText(text);
      return true;
    } catch {
      const el = document.createElement("textarea");
      el.value = text;
      el.style.position = "fixed";
      el.style.opacity = "0";
      document.body.appendChild(el);
      el.select();
      const copied = document.execCommand("copy");
      document.body.removeChild(el);
      return copied;
    }
  };

  const onStartDownload = async () => {
    setListLimitError("");
    const rawParts = splitRawUrls(rawUrl);

    const invalidUrls: string[] = [];
    const normalized: string[] = [];
    rawParts.forEach((part) => {
      const normalizedUrl = normalizeDownloadUrl(part);
      if (!normalizedUrl) {
        invalidUrls.push(part);
        return;
      }
      normalized.push(normalizedUrl);
    });

    if (invalidUrls.length > 0) {
      const examples = invalidUrls.slice(0, 3).join(", ");
      setListLimitError(t("invalidUrlError", { count: invalidUrls.length, examples }));
      return;
    }

    const urls = Array.from(new Set(normalized));
    if (urls.length === 0) return;
    setRawUrl(urls.join("\n"));

    const playlistUrls = urls.filter(isPlaylistUrl);
    if (playlistUrls.length > 1) {
      setListLimitError(t("playlistLimitError"));
      return;
    }

    const grantedDir = await ensureDownloadDirAuthorized();
    if (!grantedDir) {
      return;
    }

    await enqueueDownloads({
      urls,
      mode: settings.preferAudioOnly ? "audio" : "video",
      uiLanguage: i18n.resolvedLanguage || i18n.language || "en-US",
      exportMp3: settings.preferAudioOnly ? settings.audioOnlyAutoMp3 : false,
      subtitleEnabled: !settings.preferAudioOnly && settings.embedSubtitleByDefault,
    });
  };

  const onTaskContextMenu = (e: MouseEvent<HTMLElement>, taskId: string) => {
    e.preventDefault();
    setContextMenu({ x: e.clientX, y: e.clientY, taskId });
  };

  const resolveMenuActions = (task: DownloadTask): ContextAction[] => {
    if (isRunningStatus(task.status)) return ["pause", "copy_link", "copy_log", "delete"];
    if (isRetryableStatus(task.status)) return ["retry", "copy_link", "copy_log", "delete"];
    if (task.status === "done") return ["open_dir", "copy_link", "copy_log", "delete"];
    return ["copy_link", "copy_log", "delete"];
  };

  const onContextAction = async (action: ContextAction) => {
    if (!contextMenu) return;
    const task = tasks[contextMenu.taskId];
    if (!task) return;

    setContextMenu(null);
    if (action === "pause") {
      await cancelTask(task.taskId);
      return;
    }
    if (action === "retry") {
      await retryTask(task.taskId);
      return;
    }
    if (action === "open_dir") {
      await openDownloadDir();
      return;
    }
    if (action === "copy_link") {
      if (task.url) {
        const copied = await copyText(task.url);
        if (!copied) {
          setToastText(t("toastCopyFailedLogFailed"));
        }
      }
      return;
    }
    if (action === "copy_log") {
      const log = await getTaskLog(task.taskId);
      const displayLog = log.trim() ? log : t("toastCopyFailedLogEmpty");
      if (log.trim()) {
        const copied = await copyText(log);
        if (copied) {
          setToastText(t("toastCopyFailedLogSuccess"));
        } else {
          setToastText(t("toastCopyFailedLogFailed"));
          setFailedLogDialog({ taskId: task.taskId, log: displayLog });
        }
      } else {
        setToastText(t("toastCopyFailedLogEmpty"));
        setFailedLogDialog({ taskId: task.taskId, log: displayLog });
      }
      return;
    }
    if (action === "delete") {
      setDeleteFileChecked(false);
      setDeleteDialogTaskId(task.taskId);
    }
  };

  return (
    <section className="download-page card">
      <div className="main-body">
        <article className="url-card">
          {rawUrl.trim().length > 0 ? (
            <button className="url-clear-btn" onClick={() => setRawUrl("")} aria-label={t("clearInput")} title={t("clearInput")}>
              <img src={clearIcon} alt="" aria-hidden="true" />
            </button>
          ) : null}
          <textarea
            ref={urlInputRef}
            className="url-input"
            placeholder={t("downloadPlaceholder")}
            value={rawUrl}
            rows={1}
            autoCorrect="off"
            autoCapitalize="off"
            spellCheck={false}
            onPaste={onPasteUrl}
            onChange={(e) => {
              setRawUrl(e.target.value);
              requestAnimationFrame(resizeUrlInput);
            }}
          />
        </article>

        <div className="actions-line">
          <div className="actions-left">
            <button className="button button-primary fixed" onClick={() => void onStartDownload()} disabled={isSubmitting}>
              {isSubmitting ? t("submitting") : t("startDownload")}
            </button>
            <button className="button fixed" onClick={() => clearTasks()}>
              {t("clearTasks")}
            </button>
          </div>
          <label className="switch-inline">
            <span>{t("audioOnly")}</span>
            <input
              type="checkbox"
              checked={settings.preferAudioOnly}
              onChange={(e) => {
                setPreferAudioOnly(e.target.checked);
                void saveToBackend();
              }}
            />
            <span className="audio-only-popover" role="tooltip">
              {t("audioOnlyPopoverHint")}
              <br />
              {t("audioOnlyPopoverHintMeta")}
            </span>
          </label>
        </div>

        <section className="task-list">
          {allTasks.length === 0 ? <p className="muted">{t("noTasks")}</p> : null}
          {allTasks.map((task) => (
            <article key={task.taskId} className="task-item" onContextMenu={(e) => onTaskContextMenu(e, task.taskId)}>
              <div className="task-title-row">
                <b className="task-title-text">{task.title || task.url || task.taskId}</b>
                <div className="task-tags">
                  {task.mode === "audio" ? <span className="status-badge status-audio">{t("tagAudio")}</span> : null}
                  {isPlaylistUrl(task.url) ? <span className="status-badge status-playlist">{t("tagPlaylist")}</span> : null}
                  <span className={`status-badge ${statusTagClass(task.status)}`}>{getTaskStatusLabel(task.status, t)}</span>
                </div>
              </div>
              <div className="progress">
                <i style={{ width: `${Math.min(100, Math.max(0, task.percent))}%` }} />
              </div>
              <div className="task-progress-line">
                <p className="muted">
                  {task.playlistTotal
                    ? [
                        `${task.percent.toFixed(1)}%`,
                        t("playlistProgressInline", {
                          done: Math.min(task.playlistTotal, Math.max(0, task.playlistCompleted ?? 0)),
                          total: task.playlistTotal,
                        }),
                        task.speed || null,
                        task.eta ? `ETA ${task.eta}` : null,
                      ]
                        .filter(Boolean)
                        .join(", ")
                    : `${task.percent.toFixed(1)}%`}
                </p>
                {task.status === "failed" && task.requiresLogin ? (
                  <span className="need-login-text">{t("tagNeedLogin")}</span>
                ) : null}
              </div>
            </article>
          ))}
        </section>
      </div>

      {contextMenu ? (
        <div className="context-menu" style={{ left: contextMenu.x, top: contextMenu.y }} onClick={(e) => e.stopPropagation()}>
          {resolveMenuActions(tasks[contextMenu.taskId]).map((action) => (
            <button
              key={action}
              className={action === "delete" ? "context-item context-item-danger" : "context-item"}
              onClick={() => void onContextAction(action)}
            >
              {action === "pause" ? t("contextPause") : null}
              {action === "retry" ? t("contextRetry") : null}
              {action === "open_dir" ? t("contextOpenDir") : null}
              {action === "copy_link" ? t("contextCopyLink") : null}
              {action === "copy_log" ? t("contextCopyFailedLog") : null}
              {action === "delete" ? t("contextDelete") : null}
            </button>
          ))}
        </div>
      ) : null}

      {deleteDialogTaskId ? (
        <div className="confirm-backdrop">
          <div className="confirm-dialog card">
            <h4>{t("confirmDeleteTask")}</h4>
            <label className="switch-inline">
              <input type="checkbox" checked={deleteFileChecked} onChange={(e) => setDeleteFileChecked(e.target.checked)} />
              <span>{t("deleteAlsoFile")}</span>
            </label>
            <div className="confirm-actions">
              <button className="button" onClick={() => setDeleteDialogTaskId(null)}>
                {t("cancel")}
              </button>
              <button
                className="button button-primary"
                onClick={async () => {
                  await deleteTask(deleteDialogTaskId, deleteFileChecked);
                  setDeleteDialogTaskId(null);
                }}
              >
                {t("confirmDelete")}
              </button>
            </div>
          </div>
        </div>
      ) : null}

      {listLimitError ? (
        <div className="float-tip">
          <span>{listLimitError}</span>
          <button className="button" onClick={() => setListLimitError("")}>
            {t("acknowledge")}
          </button>
        </div>
      ) : null}

      {toastText ? <div className="toast-tip">{toastText}</div> : null}

      {failedLogDialog ? (
        <div className="confirm-backdrop">
          <div className="confirm-dialog card failed-log-dialog">
            <h4>{t("failedLogDialogTitle", { taskId: failedLogDialog.taskId })}</h4>
            <textarea className="input failed-log-textarea" value={failedLogDialog.log} readOnly />
            <div className="confirm-actions">
              <button className="button" onClick={() => setFailedLogDialog(null)}>
                {t("close")}
              </button>
              <button
                className="button button-primary"
                onClick={async () => {
                  const copied = await copyText(failedLogDialog.log);
                  setToastText(copied ? t("toastCopyFailedLogSuccess") : t("toastCopyFailedLogFailed"));
                }}
              >
                {t("contextCopyFailedLog")}
              </button>
            </div>
          </div>
        </div>
      ) : null}
    </section>
  );
}
