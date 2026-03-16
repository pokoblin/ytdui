export type TaskStatus =
  | "queued"
  | "fetching_meta"
  | "downloading"
  | "post_processing"
  | "done"
  | "failed"
  | "canceled";

export type DownloadMode = "video" | "audio";

export type DownloadTask = {
  taskId: string;
  url: string;
  title?: string;
  mode: DownloadMode;
  status: TaskStatus;
  message?: string;
  requiresLogin?: boolean;
  percent: number;
  speed?: string;
  eta?: string;
  playlistCompleted?: number;
  playlistTotal?: number;
  createdAt: number;
  updatedAt: number;
};

export type StartDownloadPayload = {
  url: string;
  mode: DownloadMode;
  uiLanguage: string;
  exportMp3: boolean;
  subtitleEnabled: boolean;
  selectedVideoFormatId?: string;
  selectedAudioFormatId?: string;
};

export type FormatItem = {
  id: string;
  ext: string;
  note: string;
};
