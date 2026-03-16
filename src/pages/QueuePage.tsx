import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { getTaskStatusLabel, isRetryableStatus, isRunningStatus, STATUS_FILTER_I18N_KEY_MAP } from "@/lib/taskStatus";
import { useDownloadStore } from "@/stores/downloadStore";
import type { DownloadTask, TaskStatus } from "@/types/download";

function formatDate(ts: number): string {
  const d = new Date(ts);
  return `${d.toLocaleDateString()} ${d.toLocaleTimeString()}`;
}

function finalError(task: DownloadTask, t: (key: string) => string): string {
  return task.message || t("noErrorDetail");
}

export function QueuePage() {
  const { t } = useTranslation();
  const { tasks, cancelTask, retryTask, retryFailedTasks, removeTask, clearFinished } = useDownloadStore();
  const [keyword, setKeyword] = useState("");
  const [statusFilter, setStatusFilter] = useState<"all" | TaskStatus>("all");
  const [selectedTaskId, setSelectedTaskId] = useState<string>("");

  const filters = useMemo<Array<{ label: string; value: "all" | TaskStatus }>>(
    () => [
      { label: t("filterAll"), value: "all" },
      { label: t(STATUS_FILTER_I18N_KEY_MAP.queued), value: "queued" },
      { label: t(STATUS_FILTER_I18N_KEY_MAP.fetching_meta), value: "fetching_meta" },
      { label: t(STATUS_FILTER_I18N_KEY_MAP.downloading), value: "downloading" },
      { label: t(STATUS_FILTER_I18N_KEY_MAP.done), value: "done" },
      { label: t(STATUS_FILTER_I18N_KEY_MAP.failed), value: "failed" },
      { label: t(STATUS_FILTER_I18N_KEY_MAP.canceled), value: "canceled" },
    ],
    [t]
  );

  const allTasks = useMemo(() => Object.values(tasks).sort((a, b) => b.createdAt - a.createdAt), [tasks]);

  const summary = useMemo(() => {
    const running = allTasks.filter((task) => isRunningStatus(task.status)).length;
    const done = allTasks.filter((t) => t.status === "done").length;
    const failed = allTasks.filter((t) => t.status === "failed").length;
    return { running, done, failed, total: allTasks.length };
  }, [allTasks]);

  const filteredTasks = useMemo(() => {
    const q = keyword.trim().toLowerCase();
    return allTasks.filter((task) => {
      if (statusFilter !== "all" && task.status !== statusFilter) {
        return false;
      }
      if (!q) return true;
      return (
        task.url.toLowerCase().includes(q) ||
        task.taskId.toLowerCase().includes(q) ||
        (task.title?.toLowerCase().includes(q) ?? false)
      );
    });
  }, [allTasks, keyword, statusFilter]);

  const failedTasks = useMemo(() => allTasks.filter((t) => t.status === "failed"), [allTasks]);

  const onRetryAllFailed = async () => {
    await retryFailedTasks();
  };

  const onExportFailedReport = () => {
    const report = {
      exportedAt: new Date().toISOString(),
      totalFailed: failedTasks.length,
      items: failedTasks.map((task) => ({
        taskId: task.taskId,
        url: task.url,
        status: task.status,
        createdAt: task.createdAt,
        updatedAt: task.updatedAt,
        message: task.message ?? "",
      })),
    };

    const blob = new Blob([JSON.stringify(report, null, 2)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    const date = new Date().toISOString().replace(/[:.]/g, "-");
    a.href = url;
    a.download = `ytdui-failed-report-${date}.json`;
    document.body.appendChild(a);
    a.click();
    a.remove();
    URL.revokeObjectURL(url);
  };

  const selectedTask = useMemo(
    () => filteredTasks.find((t) => t.taskId === selectedTaskId) ?? filteredTasks[0],
    [filteredTasks, selectedTaskId]
  );

  return (
    <section className="stack gap-3">
      <article className="card panel queue-toolbar">
        <div className="grid-two">
          <input
            className="input"
            placeholder={t("queueSearchPlaceholder")}
            value={keyword}
            onChange={(e) => setKeyword(e.target.value)}
          />
          <select className="input" value={statusFilter} onChange={(e) => setStatusFilter(e.target.value as "all" | TaskStatus)}>
            {filters.map((f) => (
              <option key={f.value} value={f.value}>
                {f.label}
              </option>
            ))}
          </select>
        </div>
        <div className="actions-row">
          <button className="button" onClick={() => clearFinished()}>{t("clearFinished")}</button>
          <button className="button" onClick={() => void onRetryAllFailed()} disabled={failedTasks.length === 0}>
            {t("retryFailedAll")}
          </button>
          <button className="button" onClick={onExportFailedReport} disabled={failedTasks.length === 0}>
            {t("exportFailedReport")}
          </button>
          <button className="button" onClick={() => setKeyword("")}>{t("clearFilter")}</button>
        </div>
        <p className="muted">{t("queueSummary", summary)}</p>
      </article>

      <div className="queue-layout">
        <section className="stack gap-3">
          {filteredTasks.length === 0 && (
            <article className="card panel">
              <p className="muted">{t("noMatchedTasks")}</p>
            </article>
          )}

          {filteredTasks.map((task) => (
            <article
              className={`card panel queue-item ${selectedTask?.taskId === task.taskId ? "queue-item-selected" : ""}`}
              key={task.taskId}
              onClick={() => setSelectedTaskId(task.taskId)}
            >
              <div className="thumb" />
              <div>
                <div className="task-top">
                  <b>{task.title || task.url || task.taskId}</b>
                  <span className="badge">{getTaskStatusLabel(task.status, t)}</span>
                </div>
                <p className="muted">{t("taskId")}: {task.taskId}</p>
                <div className="progress">
                  <i style={{ width: `${Math.min(100, Math.max(0, task.percent))}%` }} />
                </div>
                <p className="muted">
                  {task.percent.toFixed(1)}% {task.speed ? `· ${task.speed}` : ""} {task.eta ? `· ETA ${task.eta}` : ""}
                </p>
              </div>
              <div className="actions-row">
                {isRunningStatus(task.status) ? (
                  <button
                    className="button"
                    onClick={(e) => {
                      e.stopPropagation();
                      void cancelTask(task.taskId);
                    }}
                  >
                    {t("actionCancel")}
                  </button>
                ) : null}
                {isRetryableStatus(task.status) && (
                  <button
                    className="button"
                    onClick={(e) => {
                      e.stopPropagation();
                      void retryTask(task.taskId);
                    }}
                  >
                    {t("actionRetry")}
                  </button>
                )}
                <button
                  className="button"
                  onClick={(e) => {
                    e.stopPropagation();
                    removeTask(task.taskId);
                  }}
                >
                  {t("actionDelete")}
                </button>
              </div>
            </article>
          ))}
        </section>

        <aside className="card panel detail-panel">
          <h3>{t("taskDetails")}</h3>
          {!selectedTask && <p className="muted">{t("chooseTaskForDetails")}</p>}
          {selectedTask && (
            <div className="stack gap-3">
              <div>
                <div className="muted">{t("taskId")}</div>
                <div className="input mono">{selectedTask.taskId}</div>
              </div>
              <div>
                <div className="muted">{t("urlLabel")}</div>
                <div className="input mono">{selectedTask.url}</div>
              </div>
              <div className="grid-two">
                <div>
                  <div className="muted">{t("statusTitle")}</div>
                  <div className="input">{getTaskStatusLabel(selectedTask.status, t)}</div>
                </div>
                <div>
                  <div className="muted">{t("progress")}</div>
                  <div className="input">{selectedTask.percent.toFixed(1)}%</div>
                </div>
              </div>
              <div className="grid-two">
                <div>
                  <div className="muted">{t("createTime")}</div>
                  <div className="input">{formatDate(selectedTask.createdAt)}</div>
                </div>
                <div>
                  <div className="muted">{t("updateTime")}</div>
                  <div className="input">{formatDate(selectedTask.updatedAt)}</div>
                </div>
              </div>
              <div>
                <div className="muted">{t("failureReason")}</div>
                <div className="input mono multiline-detail">{finalError(selectedTask, t)}</div>
              </div>
            </div>
          )}
        </aside>
      </div>
    </section>
  );
}
