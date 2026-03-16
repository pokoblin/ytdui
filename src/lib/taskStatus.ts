import type { TFunction } from "i18next";
import type { TaskStatus } from "@/types/download";

export const RUNNING_TASK_STATUSES: TaskStatus[] = ["queued", "fetching_meta", "downloading", "post_processing"];
export const FINISHED_TASK_STATUSES: TaskStatus[] = ["done", "failed", "canceled"];
export const RETRYABLE_TASK_STATUSES: TaskStatus[] = ["failed", "canceled"];

const STATUS_I18N_KEY_MAP: Record<TaskStatus, string> = {
  queued: "statusQueued",
  fetching_meta: "statusFetchingMeta",
  downloading: "statusDownloading",
  post_processing: "statusPostProcessing",
  done: "statusDone",
  failed: "statusFailed",
  canceled: "statusCanceled",
};

export const STATUS_FILTER_I18N_KEY_MAP: Record<TaskStatus, string> = {
  queued: "filterQueued",
  fetching_meta: "filterFetching",
  downloading: "filterDownloading",
  post_processing: "statusPostProcessing",
  done: "filterDone",
  failed: "filterFailed",
  canceled: "filterCanceled",
};

export function isRunningStatus(status: TaskStatus): boolean {
  return RUNNING_TASK_STATUSES.includes(status);
}

export function isFinishedStatus(status: TaskStatus): boolean {
  return FINISHED_TASK_STATUSES.includes(status);
}

export function isRetryableStatus(status: TaskStatus): boolean {
  return RETRYABLE_TASK_STATUSES.includes(status);
}

export function getTaskStatusLabel(status: TaskStatus, t: TFunction): string {
  return t(STATUS_I18N_KEY_MAP[status]);
}
