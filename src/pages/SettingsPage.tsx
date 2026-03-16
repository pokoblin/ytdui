import { useEffect, useRef, useState, type ClipboardEvent } from "react";
import { useTranslation } from "react-i18next";
import { useSettingsStore } from "@/stores/settingsStore";
import type { LanguageMode, ThemeMode, VideoQualityMode } from "@/types/settings";
import clearIcon from "@/assets/icons/clear.svg";

const TOKENS = [
  { token: "{title}", labelKey: "filenameTokenTitle" },
  { token: "{upload_date}", labelKey: "filenameTokenUploadDate" },
  { token: "{id}", labelKey: "filenameTokenId" },
  { token: "{uploader}", labelKey: "filenameTokenUploader" },
  { token: "{resolution}", labelKey: "filenameTokenResolution" },
] as const;
const AUDIO_TRACK_OPTIONS = [
  { code: "default", labelKey: "audioTrackDefault" },
  { code: "all_existing", labelKey: "audioTrackAllExisting" },
  { code: "en", labelKey: "audioTrackEn" },
  { code: "ja", labelKey: "audioTrackJa" },
  { code: "ko", labelKey: "audioTrackKo" },
  { code: "zh-hans", labelKey: "audioTrackZhHans" },
  { code: "zh-hant", labelKey: "audioTrackZhHant" },
  { code: "es", labelKey: "audioTrackEs" },
  { code: "fr", labelKey: "audioTrackFr" },
  { code: "de", labelKey: "audioTrackDe" },
  { code: "pt", labelKey: "audioTrackPt" },
  { code: "ru", labelKey: "audioTrackRu" },
  { code: "ar", labelKey: "audioTrackAr" },
  { code: "hi", labelKey: "audioTrackHi" },
] as const;

export function SettingsPage() {
  const { t, i18n } = useTranslation();
  const {
    settings,
    setThemeMode,
    setLanguage,
    setConcurrentDownloads,
    setFilenameTemplate,
    setEmbedSubtitleByDefault,
    setMultiAudioLanguages,
    setAudioOnlyAutoMp3,
    setDefaultVideoQuality,
    setCookies,
    setProxyUrl,
    chooseDownloadDir,
    saveToBackend,
  } = useSettingsStore();
  const cookiesInputRef = useRef<HTMLTextAreaElement | null>(null);
  const multiAudioDropdownRef = useRef<HTMLDetailsElement | null>(null);
  const [isMultiAudioOpen, setIsMultiAudioOpen] = useState(false);

  useEffect(() => {
    resizeCookiesInput();
  }, [settings.cookies]);

  useEffect(() => {
    const handlePointerDown = (event: MouseEvent) => {
      if (!isMultiAudioOpen) return;
      const target = event.target as Node | null;
      if (!target) return;
      const dropdown = multiAudioDropdownRef.current;
      if (!dropdown) return;
      if (dropdown.contains(target)) return;
      setIsMultiAudioOpen(false);
    };
    document.addEventListener("mousedown", handlePointerDown);
    return () => document.removeEventListener("mousedown", handlePointerDown);
  }, [isMultiAudioOpen]);

  const resizeCookiesInput = () => {
    const el = cookiesInputRef.current;
    if (!el) return;
    el.style.height = "auto";
    const lineHeight = 20;
    const maxHeight = lineHeight * 5;
    el.style.height = `${Math.min(el.scrollHeight, maxHeight)}px`;
    el.style.overflowY = el.scrollHeight > maxHeight ? "scroll" : "hidden";
  };

  const onPasteCookies = (event: ClipboardEvent<HTMLTextAreaElement>) => {
    const pasted = event.clipboardData.getData("text");
    if (!pasted) return;
    event.preventDefault();
    const nextValue = pasted.trim();
    setCookies(settings.cookies.trim() ? `${settings.cookies.trim()}\n${nextValue}` : nextValue);
    void saveToBackend();
    requestAnimationFrame(resizeCookiesInput);
  };

  const appendToken = (token: (typeof TOKENS)[number]["token"]) => {
    const nextTemplate = settings.filenameTemplate.trim() ? `${settings.filenameTemplate}_${token}` : token;
    setFilenameTemplate(nextTemplate);
    void saveToBackend();
  };

  const selectedAudioLanguages = settings.multiAudioLanguages.length > 0 ? settings.multiAudioLanguages : ["default"];
  const allExistingSelected = selectedAudioLanguages.includes("all_existing");

  const toggleAudioLanguage = (code: string) => {
    if (code === "default") return;
    if (allExistingSelected && code !== "all_existing") return;
    const current = selectedAudioLanguages.filter((item, idx, arr) => arr.indexOf(item) === idx);
    if (code === "all_existing") {
      const next = current.includes("all_existing") ? ["default"] : ["all_existing"];
      setMultiAudioLanguages(next);
      void saveToBackend();
      return;
    }
    const has = current.includes(code);
    const next = has ? current.filter((item) => item !== code) : [...current, code];
    setMultiAudioLanguages(next);
    void saveToBackend();
  };

  const multiAudioSummary = AUDIO_TRACK_OPTIONS.filter((option) => selectedAudioLanguages.includes(option.code))
    .map((option) => t(option.labelKey))
    .join(" / ");
  const isEnglishUi = (i18n.resolvedLanguage || i18n.language || "").toLowerCase().startsWith("en");

  return (
    <section className="settings-page card">
      <div className="settings-list">
        <div className="setting-item">
          <div className="setting-row">
            <span className="setting-title">{t("settingsAppearance")}</span>
            <select
              className="input compact"
              value={settings.themeMode}
              onChange={(e) => {
                setThemeMode(e.target.value as ThemeMode);
                void saveToBackend();
              }}
            >
              <option value="auto">{t("themeAuto")}</option>
              <option value="light">{t("themeLight")}</option>
              <option value="dark">{t("themeDark")}</option>
            </select>
          </div>
        </div>

        <div className="setting-item">
          <div className="setting-row">
            <span className="setting-title">{t("settingsLanguage")}</span>
            <select
              className="input compact"
              value={settings.language}
              onChange={(e) => {
                setLanguage(e.target.value as LanguageMode);
                void saveToBackend();
              }}
            >
              <option value="auto">{t("languageAuto")}</option>
              <option value="en-US">{t("languageEnUS")}</option>
              <option value="zh-CN">{t("languageZhCN")}</option>
              <option value="zh-TW">{t("languageZhTW")}</option>
              <option value="ja-JP">{t("languageJaJP")}</option>
              <option value="ko-KR">{t("languageKoKR")}</option>
              <option value="es-ES">{t("languageEsES")}</option>
            </select>
          </div>
        </div>

        <div className="setting-item">
          <div className="setting-row">
            <span className="setting-title">{t("settingsDownloadDir")}</span>
            <button
              className="button settings-dir-button"
              onClick={async () => {
                const selected = await chooseDownloadDir();
                if (selected) {
                  await saveToBackend();
                }
              }}
            >
              {t("chooseDir")}
            </button>
          </div>
          <p className="muted">{settings.downloadDir || t("notSelectedDir")}</p>
        </div>

        <div className="setting-item">
          <div className="setting-row">
            <span className="setting-title">{t("settingsConcurrentDownloads")}</span>
            <select
              className="input compact"
              value={settings.concurrentDownloads}
              onChange={(e) => {
                setConcurrentDownloads(Number(e.target.value) as 1 | 2 | 3 | 4 | 5);
                void saveToBackend();
              }}
            >
              {[1, 2, 3, 4, 5].map((n) => (
                <option key={n} value={n}>
                  {n}
                </option>
              ))}
            </select>
          </div>
        </div>

        <div className="setting-item">
          <div className="setting-row">
            <span className="setting-title">{t("settingsVideoQuality")}</span>
            <select
              className="input compact"
              value={settings.defaultVideoQuality}
              onChange={(e) => {
                setDefaultVideoQuality(e.target.value as VideoQualityMode);
                void saveToBackend();
              }}
            >
              <option value="best">{t("videoQualityBest")}</option>
              <option value="8k">8K</option>
              <option value="4k">4K</option>
              <option value="1080p">1080P</option>
              <option value="720p">720P</option>
            </select>
          </div>
          <p className="muted">{t("settingsVideoQualityHint")}</p>
        </div>

        <div className="setting-item setting-item-input-below">
          <div className="setting-row flex-column">
            <span className="setting-title">{t("settingsMultiAudioTracks")}</span>
            <details ref={multiAudioDropdownRef} className="multi-select-dropdown" open={isMultiAudioOpen}>
              <summary
                className="input multi-select-trigger"
                onClick={(event) => {
                  event.preventDefault();
                  setIsMultiAudioOpen((prev) => !prev);
                }}
              >
                {multiAudioSummary}
              </summary>
              <div className="multi-select-menu">
                {AUDIO_TRACK_OPTIONS.map((option) => {
                  const checked = option.code === "default" ? !allExistingSelected : selectedAudioLanguages.includes(option.code);
                  const disabled = option.code === "default" || (allExistingSelected && option.code !== "all_existing");
                  return (
                    <label key={option.code} className={`multi-select-option${disabled ? " disabled" : ""}`}>
                      <input type="checkbox" checked={checked} disabled={disabled} onChange={() => toggleAudioLanguage(option.code)} />
                      <span>{t(option.labelKey)}</span>
                    </label>
                  );
                })}
              </div>
            </details>
            <p className="muted">{t("settingsMultiAudioTracksHint")}</p>
          </div>
        </div>

        <div className="setting-item">
          <label className="setting-row switch-row">
            <span className="setting-title">{t("settingsAutoSubtitle")}</span>
            <input
              type="checkbox"
              checked={settings.embedSubtitleByDefault}
              disabled={settings.preferAudioOnly}
              onChange={(e) => {
                setEmbedSubtitleByDefault(e.target.checked);
                void saveToBackend();
              }}
            />
          </label>
          {settings.preferAudioOnly ? <p className="muted">{t("settingsAutoSubtitleVideoOnlyHint")}</p> : null}
        </div>

        <div className="setting-item">
          <label className="setting-row switch-row">
            <span className="setting-title">{t("settingsAudioAutoMp3")}</span>
            <input
              type="checkbox"
              checked={settings.audioOnlyAutoMp3}
              onChange={(e) => {
                setAudioOnlyAutoMp3(e.target.checked);
                void saveToBackend();
              }}
            />
          </label>
          <p className="muted">{t("settingsAudioAutoMp3Hint")}</p>
        </div>

        <div className="setting-item setting-group">
          <div className="setting-row flex-column">
            <span className="setting-title">{t("settingsFilenameTemplate")}</span>
            <div className="token-list">
              {TOKENS.map((item) => (
                <button key={item.token} className="token" onClick={() => appendToken(item.token)}>
                  {isEnglishUi ? item.token : `${t(item.labelKey)} ${item.token}`}
                </button>
              ))}
            </div>
            <input
              className="input"
              value={settings.filenameTemplate}
              onChange={(e) => {
                setFilenameTemplate(e.target.value);
                void saveToBackend();
              }}
              placeholder={t("filenamePlaceholder")}
            />
          </div>
        </div>

        <div className="setting-item setting-group">
          <div className="setting-row flex-column">
            <span className="setting-title">{t("settingsCookies")}</span>
            <p className="muted">{t("settingsCookiesHint")}</p>
            <article className="url-card settings-textarea-card">
              {settings.cookies.trim().length > 0 ? (
                <button
                  className="url-clear-btn"
                  onClick={() => {
                    setCookies("");
                    void saveToBackend();
                  }}
                  aria-label={t("clearInput")}
                  title={t("clearInput")}
                >
                  <img src={clearIcon} alt="" aria-hidden="true" />
                </button>
              ) : null}
              <textarea
                ref={cookiesInputRef}
                className="url-input"
                rows={1}
                value={settings.cookies}
                placeholder={t("cookiesPlaceholder")}
                autoCorrect="off"
                autoCapitalize="off"
                spellCheck={false}
                onPaste={onPasteCookies}
                onChange={(e) => {
                  setCookies(e.target.value);
                  void saveToBackend();
                  requestAnimationFrame(resizeCookiesInput);
                }}
              />
            </article>
          </div>
        </div>

        <div className="setting-item setting-item-input-below">
          <div className="setting-row flex-column">
            <span className="setting-title">{t("settingsProxy")}</span>
            <input
              className="input"
              value={settings.proxyUrl}
              onChange={(e) => {
                setProxyUrl(e.target.value);
                void saveToBackend();
              }}
              placeholder={t("settingsProxyPlaceholder")}
              autoCorrect="off"
              autoCapitalize="off"
              spellCheck={false}
            />
          </div>
        </div>
      </div>
    </section>
  );
}
