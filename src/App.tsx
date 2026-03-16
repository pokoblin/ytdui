import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { DownloadPage } from "@/pages/DownloadPage";
import { SettingsPage } from "@/pages/SettingsPage";
import { AboutPage } from "@/pages/AboutPage";
import { useDownloadStore } from "@/stores/downloadStore";
import { useSettingsStore } from "@/stores/settingsStore";
import i18n, { resolveI18nLanguage } from "@/lib/i18n";

type Tab = "download" | "settings" | "about";

export function App() {
  const [tab, setTab] = useState<Tab>("download");
  const { t } = useTranslation();
  const { settings, isLoading, loadFromBackend, chooseDownloadDir } = useSettingsStore();
  const bindDownloadEvents = useDownloadStore((s) => s.bindEvents);

  useEffect(() => {
    void loadFromBackend();
  }, [loadFromBackend]);

  useEffect(() => {
    void bindDownloadEvents();
  }, [bindDownloadEvents]);

  useEffect(() => {
    void i18n.changeLanguage(resolveI18nLanguage(settings.language));
  }, [settings.language]);

  useEffect(() => {
    const media = window.matchMedia("(prefers-color-scheme: dark)");

    const applyTheme = () => {
      const resolved = settings.themeMode === "auto" ? (media.matches ? "dark" : "light") : settings.themeMode;
      document.documentElement.setAttribute("data-theme", resolved);
    };

    applyTheme();
    const onChange = () => {
      if (settings.themeMode === "auto") {
        applyTheme();
      }
    };
    media.addEventListener("change", onChange);
    return () => media.removeEventListener("change", onChange);
  }, [settings.themeMode]);

  useEffect(() => {
    if (import.meta.env.DEV) return;

    const onContextMenu = (event: MouseEvent) => {
      const target = event.target;
      if (target instanceof Element && target.closest(".task-item")) {
        return;
      }
      event.preventDefault();
    };

    window.addEventListener("contextmenu", onContextMenu, true);
    return () => window.removeEventListener("contextmenu", onContextMenu, true);
  }, []);

  const needsFirstLaunchSetup = !isLoading && settings.downloadDir.trim().length === 0;
  const tabs: Array<{ value: Tab; labelKey: "tabDownload" | "tabSettings" | "tabAbout" }> = [
    { value: "download", labelKey: "tabDownload" },
    { value: "settings", labelKey: "tabSettings" },
    { value: "about", labelKey: "tabAbout" },
  ];

  const currentPage = tab === "download" ? <DownloadPage /> : tab === "settings" ? <SettingsPage /> : <AboutPage />;

  return (
    <main className="app-shell">
      <header className="top-tabs card">
        {tabs.map((tabOption) => (
          <button
            key={tabOption.value}
            className={tab === tabOption.value ? "tab active" : "tab"}
            onClick={() => setTab(tabOption.value)}
          >
            {t(tabOption.labelKey)}
          </button>
        ))}
      </header>

      {currentPage}

      {needsFirstLaunchSetup && (
        <div className="first-launch-backdrop">
          <section className="card first-launch-modal">
            <h2>{t("firstLaunchTitle")}</h2>
            <p className="muted">{t("firstLaunchDesc")}</p>
            <div className="input">{settings.downloadDir || t("notSelectedDir")}</div>
            <div className="actions-row">
              <button className="button button-primary" onClick={() => void chooseDownloadDir()}>
                {t("chooseDirAndGrant")}
              </button>
            </div>
          </section>
        </div>
      )}
    </main>
  );
}
