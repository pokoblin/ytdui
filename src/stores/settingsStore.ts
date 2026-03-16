import { create } from "zustand";
import { invoke } from "@tauri-apps/api/core";
import {
  DEFAULT_SETTINGS,
  type AppSettings,
  type BinaryStatus,
  type LanguageMode,
  type ThemeMode,
  type VideoQualityMode,
} from "@/types/settings";

type SettingsState = {
  settings: AppSettings;
  isLoading: boolean;
  isSaving: boolean;
  error: string | null;
  binaryStatus: BinaryStatus | null;
  setLanguage: (language: LanguageMode) => void;
  setThemeMode: (themeMode: ThemeMode) => void;
  setConcurrentDownloads: (value: 1 | 2 | 3 | 4 | 5) => void;
  setDownloadDir: (path: string) => void;
  setFilenameTemplate: (value: string) => void;
  setEmbedSubtitleByDefault: (value: boolean) => void;
  setMultiAudioLanguages: (value: string[]) => void;
  setAudioOnlyAutoMp3: (value: boolean) => void;
  setPreferAudioOnly: (value: boolean) => void;
  setDefaultVideoQuality: (value: VideoQualityMode) => void;
  setCookies: (value: string) => void;
  setProxyUrl: (value: string) => void;
  loadFromBackend: () => Promise<void>;
  saveToBackend: () => Promise<void>;
  chooseDownloadDir: () => Promise<string | null>;
  ensureDownloadDirAuthorized: () => Promise<string | null>;
  refreshBinaryStatus: () => Promise<void>;
};

export const useSettingsStore = create<SettingsState>((set, get) => ({
  settings: DEFAULT_SETTINGS,
  isLoading: false,
  isSaving: false,
  error: null,
  binaryStatus: null,
  setLanguage: (language) => setSetting(set, "language", language),
  setThemeMode: (themeMode) => setSetting(set, "themeMode", themeMode),
  setConcurrentDownloads: (concurrentDownloads) => setSetting(set, "concurrentDownloads", concurrentDownloads),
  setDownloadDir: (downloadDir) => setSetting(set, "downloadDir", downloadDir),
  setFilenameTemplate: (filenameTemplate) => setSetting(set, "filenameTemplate", filenameTemplate),
  setEmbedSubtitleByDefault: (embedSubtitleByDefault) =>
    setSetting(set, "embedSubtitleByDefault", embedSubtitleByDefault),
  setMultiAudioLanguages: (multiAudioLanguages) => setSetting(set, "multiAudioLanguages", multiAudioLanguages),
  setAudioOnlyAutoMp3: (audioOnlyAutoMp3) => setSetting(set, "audioOnlyAutoMp3", audioOnlyAutoMp3),
  setPreferAudioOnly: (preferAudioOnly) => setSetting(set, "preferAudioOnly", preferAudioOnly),
  setDefaultVideoQuality: (defaultVideoQuality) => setSetting(set, "defaultVideoQuality", defaultVideoQuality),
  setCookies: (cookies) => setSetting(set, "cookies", cookies),
  setProxyUrl: (proxyUrl) => setSetting(set, "proxyUrl", proxyUrl),
  loadFromBackend: async () => {
    set({ isLoading: true, error: null });
    try {
      await invoke("init_app");
      const settings = await invoke<AppSettings>("get_settings");
      const binaryStatus = await invoke<BinaryStatus>("get_binary_status");
      set({ settings, binaryStatus, isLoading: false });
    } catch (e) {
      set({
        settings: DEFAULT_SETTINGS,
        isLoading: false,
        error: e instanceof Error ? e.message : "加载设置失败",
      });
    }
  },
  saveToBackend: async () => {
    set({ isSaving: true, error: null });
    const settings = get().settings;
    try {
      await invoke("update_settings", { payload: settings });
      set({ isSaving: false });
    } catch (e) {
      set({
        isSaving: false,
        error: e instanceof Error ? e.message : "保存设置失败",
      });
    }
  },
  chooseDownloadDir: async () => {
    set({ error: null });
    try {
      const selected = await invoke<string | null>("choose_download_dir");
      if (selected) {
        set((s) => ({
          settings: {
            ...s.settings,
            downloadDir: selected,
            downloadDirAuthorized: true,
          },
        }));
      }
      return selected;
    } catch (e) {
      set({
        error: e instanceof Error ? e.message : "选择目录失败",
      });
      return null;
    }
  },
  ensureDownloadDirAuthorized: async () => {
    set({ error: null });
    try {
      const selected = await invoke<string | null>("ensure_download_dir_authorized");
      if (selected) {
        set((s) => ({
          settings: {
            ...s.settings,
            downloadDir: selected,
            downloadDirAuthorized: true,
          },
        }));
      }
      return selected;
    } catch (e) {
      set({
        error: e instanceof Error ? e.message : "下载目录授权失败",
      });
      return null;
    }
  },
  refreshBinaryStatus: async () => {
    try {
      const binaryStatus = await invoke<BinaryStatus>("get_binary_status");
      set({ binaryStatus });
    } catch (e) {
      set({
        error: e instanceof Error ? e.message : "获取二进制状态失败",
      });
    }
  },
}));

function setSetting<K extends keyof AppSettings>(
  set: (fn: (state: SettingsState) => Partial<SettingsState>) => void,
  key: K,
  value: AppSettings[K]
) {
  set((state) => ({ settings: { ...state.settings, [key]: value } }));
}
