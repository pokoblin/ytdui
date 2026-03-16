import { create } from "zustand";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { createJSONStorage, persist } from "zustand/middleware";
import { FINISHED_TASK_STATUSES, isRunningStatus } from "@/lib/taskStatus";
import type { DownloadTask, StartDownloadPayload, TaskStatus } from "@/types/download";

type StatusEvent = {
  taskId: string;
  status: TaskStatus;
  message?: string;
};

type ProgressEvent = {
  taskId: string;
  percent: number;
  speed?: string;
  eta?: string;
  playlistCompleted?: number;
  playlistTotal?: number;
};

type MetaEvent = {
  taskId: string;
  title?: string;
};

type DownloadState = {
  tasks: Record<string, DownloadTask>;
  listenersBound: boolean;
  isSubmitting: boolean;
  bindEvents: () => Promise<void>;
  startDownload: (payload: StartDownloadPayload) => Promise<string | null>;
  enqueueDownloads: (payload: { urls: string[] } & Omit<StartDownloadPayload, "url">) => Promise<string[]>;
  cancelTask: (taskId: string) => Promise<void>;
  openDownloadDir: () => Promise<void>;
  deleteTask: (taskId: string, deleteFile: boolean) => Promise<void>;
  retryTask: (taskId: string) => Promise<string | null>;
  retryFailedTasks: () => Promise<string[]>;
  getTaskLog: (taskId: string) => Promise<string>;
  removeTask: (taskId: string) => void;
  clearFinished: () => void;
  clearTasks: () => void;
};

let unlistenStatus: UnlistenFn | null = null;
let unlistenProgress: UnlistenFn | null = null;
let unlistenMeta: UnlistenFn | null = null;

function isLoginRequiredError(message?: string): boolean {
  if (!message) return false;
  const text = message.toLowerCase();
  return (
    text.includes("sign in to confirm you're not a bot") ||
    text.includes("sign in to confirm you’re not a bot") ||
    text.includes("use --cookies-from-browser") ||
    text.includes("use --cookies")
  );
}

function createQueuedTask(taskId: string, url: string, mode: DownloadTask["mode"]): DownloadTask {
  const now = Date.now();
  return {
    taskId,
    url,
    mode,
    status: "queued",
    requiresLogin: undefined,
    percent: 0,
    createdAt: now,
    updatedAt: now,
  };
}

function createRetriedTask(base: DownloadTask, newTaskId: string, message: string): DownloadTask {
  const now = Date.now();
  return {
    ...base,
    taskId: newTaskId,
    status: "queued",
    percent: 0,
    requiresLogin: undefined,
    message,
    createdAt: now,
    updatedAt: now,
  };
}

function removeTaskFromMap(tasks: Record<string, DownloadTask>, taskId: string): Record<string, DownloadTask> {
  const next = { ...tasks };
  delete next[taskId];
  return next;
}

function updateTaskInMap(
  tasks: Record<string, DownloadTask>,
  taskId: string,
  updater: (task: DownloadTask) => DownloadTask
): Record<string, DownloadTask> | null {
  const existing = tasks[taskId];
  if (!existing) return null;
  return {
    ...tasks,
    [taskId]: updater(existing),
  };
}

function normalizeRecoveredTasks(tasks: Record<string, DownloadTask>): Record<string, DownloadTask> {
  const next = { ...tasks };
  for (const task of Object.values(next)) {
    if (!task.mode) {
      task.mode = "video";
    }
    if (!task.updatedAt) {
      task.updatedAt = task.createdAt || Date.now();
    }
    if (isRunningStatus(task.status)) {
      task.status = "canceled";
      task.percent = 0;
      task.speed = undefined;
      task.eta = undefined;
      task.playlistCompleted = undefined;
      task.playlistTotal = undefined;
      task.requiresLogin = undefined;
      task.message = "应用重启后任务已中断，请手动重试";
      task.updatedAt = Date.now();
    }
    if (task.status === "done" && task.percent < 100) {
      task.percent = 100;
    }
  }
  return next;
}

export const useDownloadStore = create<DownloadState>()(
  persist(
    (set, get) => ({
      tasks: {},
      listenersBound: false,
      isSubmitting: false,

      bindEvents: async () => {
        if (get().listenersBound) return;

        unlistenStatus = await listen<StatusEvent>("task-status-changed", (event) => {
          const payload = event.payload;
          set((prev) => {
            const existing = prev.tasks[payload.taskId];
            const requiresLogin =
              payload.status === "failed"
                ? isLoginRequiredError(payload.message) || existing?.requiresLogin
                : undefined;
            const next: DownloadTask = existing
              ? {
                  ...existing,
                  status: payload.status,
                  message: payload.message,
                  requiresLogin,
                  percent: payload.status === "done" ? 100 : existing.percent,
                  playlistCompleted:
                    payload.status === "done" && existing.playlistTotal
                      ? existing.playlistTotal
                      : existing.playlistCompleted,
                  updatedAt: Date.now(),
                }
              : {
                  taskId: payload.taskId,
                  url: "",
                  mode: "video",
                  status: payload.status,
                  message: payload.message,
                  requiresLogin,
                  percent: payload.status === "done" ? 100 : 0,
                  createdAt: Date.now(),
                  updatedAt: Date.now(),
                };

            return {
              tasks: {
                ...prev.tasks,
                [payload.taskId]: next,
              },
            };
          });
        });

        unlistenProgress = await listen<ProgressEvent>("task-progress", (event) => {
          const payload = event.payload;
          set((prev) => {
            const nextTasks = updateTaskInMap(prev.tasks, payload.taskId, (task) => ({
              ...task,
              percent: payload.percent,
              speed: payload.speed,
              eta: payload.eta,
              playlistCompleted: payload.playlistCompleted,
              playlistTotal: payload.playlistTotal,
              updatedAt: Date.now(),
            }));
            if (!nextTasks) return prev;
            return {
              tasks: nextTasks,
            };
          });
        });

        unlistenMeta = await listen<MetaEvent>("task-meta-updated", (event) => {
          const payload = event.payload;
          if (!payload.title) return;

          set((prev) => {
            const nextTasks = updateTaskInMap(prev.tasks, payload.taskId, (task) => ({
              ...task,
              title: payload.title,
              updatedAt: Date.now(),
            }));
            if (!nextTasks) return prev;
            return {
              tasks: nextTasks,
            };
          });
        });

        set({ listenersBound: true });
      },

      startDownload: async (payload) => {
        set({ isSubmitting: true });
        try {
          const taskId = await invoke<string>("start_download", { payload });
          set((prev) => ({
            tasks: {
              ...prev.tasks,
              [taskId]: createQueuedTask(taskId, payload.url, payload.mode),
            },
            isSubmitting: false,
          }));
          return taskId;
        } catch {
          set({ isSubmitting: false });
          return null;
        }
      },

      enqueueDownloads: async (payload) => {
        const validUrls = payload.urls.map((u) => u.trim()).filter((u) => u.startsWith("http"));
        if (validUrls.length === 0) return [];

        try {
          const taskIds = await invoke<string[]>("enqueue_tasks", {
            payload: {
              urls: validUrls,
              mode: payload.mode,
              uiLanguage: payload.uiLanguage,
              exportMp3: payload.exportMp3,
              subtitleEnabled: payload.subtitleEnabled,
              selectedVideoFormatId: payload.selectedVideoFormatId,
              selectedAudioFormatId: payload.selectedAudioFormatId,
            },
          });

          set((prev) => {
            const next = { ...prev.tasks };
            taskIds.forEach((taskId, idx) => {
              next[taskId] = createQueuedTask(taskId, validUrls[idx] ?? "", payload.mode);
            });
            return { tasks: next };
          });

          return taskIds;
        } catch {
          return [];
        }
      },

      cancelTask: async (taskId) => {
        await invoke("cancel_task", { taskId });
      },

      openDownloadDir: async () => {
        await invoke("open_download_dir");
      },

      deleteTask: async (taskId, deleteFile) => {
        const task = get().tasks[taskId];
        await invoke("delete_task", {
          taskId,
          deleteFile,
          urlHint: task?.url ?? null,
          titleHint: task?.title ?? null,
        });
        set((prev) => ({ tasks: removeTaskFromMap(prev.tasks, taskId) }));
      },

      retryTask: async (taskId) => {
        try {
          const newTaskId = await invoke<string>("retry_task", { taskId });
          const base = get().tasks[taskId];
          if (base) {
            set((prev) => ({
              tasks: {
                ...prev.tasks,
                [newTaskId]: createRetriedTask(base, newTaskId, "手动重试任务"),
              },
            }));
          }
          return newTaskId;
        } catch {
          return null;
        }
      },

      retryFailedTasks: async () => {
        const failedTaskIds = Object.values(get().tasks)
          .filter((task) => task.status === "failed")
          .map((task) => task.taskId);

        const created: string[] = [];
        for (const taskId of failedTaskIds) {
          try {
            const newTaskId = await invoke<string>("retry_task", { taskId });
            const base = get().tasks[taskId];
            if (base) {
              set((prev) => ({
                tasks: {
                  ...prev.tasks,
                  [newTaskId]: createRetriedTask(base, newTaskId, "批量重试任务"),
                },
              }));
            }
            created.push(newTaskId);
          } catch {
            // Ignore single task retry failures and continue others.
          }
        }

        return created;
      },

      getTaskLog: async (taskId) => {
        try {
          return await invoke<string>("get_task_log", { taskId });
        } catch (e) {
          return e instanceof Error ? e.message : "获取任务日志失败";
        }
      },

      removeTask: (taskId) => {
        set((prev) => ({ tasks: removeTaskFromMap(prev.tasks, taskId) }));
      },

      clearFinished: () => {
        set((prev) => {
          const tasks = Object.fromEntries(
            Object.entries(prev.tasks).filter(([, task]) => !FINISHED_TASK_STATUSES.includes(task.status))
          );
          return { tasks };
        });
      },

      clearTasks: () => {
        set({ tasks: {} });
        void unlistenStatus?.();
        void unlistenProgress?.();
        void unlistenMeta?.();
        unlistenStatus = null;
        unlistenProgress = null;
        unlistenMeta = null;
        set({ listenersBound: false });
      },
    }),
    {
      name: "ytdui-download-tasks",
      storage: createJSONStorage(() => localStorage),
      partialize: (state) => ({ tasks: state.tasks }),
      onRehydrateStorage: () => (state) => {
        if (!state) return;
        state.tasks = normalizeRecoveredTasks(state.tasks);
      },
    }
  )
);
