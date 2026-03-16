export type LanguageMode = "auto" | "zh-CN" | "zh-TW" | "en-US" | "ja-JP" | "ko-KR" | "es-ES";
export type ThemeMode = "auto" | "light" | "dark";
export type VideoQualityMode = "best" | "8k" | "4k" | "1080p" | "720p";

export type AppSettings = {
  downloadDir: string;
  downloadDirAuthorized: boolean;
  language: LanguageMode;
  themeMode: ThemeMode;
  concurrentDownloads: 1 | 2 | 3 | 4 | 5;
  filenameTemplate: string;
  embedSubtitleByDefault: boolean;
  multiAudioLanguages: string[];
  audioOnlyAutoMp3: boolean;
  preferAudioOnly: boolean;
  defaultVideoQuality: VideoQualityMode;
  cookies: string;
  proxyUrl: string;
};

export type BinaryStatus = {
  ytDlpPath: string;
  ffmpegPath: string;
  ytDlpExists: boolean;
  ffmpegExists: boolean;
};

export const DEFAULT_SETTINGS: AppSettings = {
  downloadDir: "",
  downloadDirAuthorized: false,
  language: "auto",
  themeMode: "auto",
  concurrentDownloads: 2,
  filenameTemplate: "{title}_{id}",
  embedSubtitleByDefault: false,
  multiAudioLanguages: ["default"],
  audioOnlyAutoMp3: false,
  preferAudioOnly: false,
  defaultVideoQuality: "best",
  cookies: "",
  proxyUrl: "",
};
