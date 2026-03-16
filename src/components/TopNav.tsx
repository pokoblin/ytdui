import { useTranslation } from "react-i18next";

export type AppTab = "download" | "queue" | "settings";

type Props = {
  active: AppTab;
  onChange: (tab: AppTab) => void;
};

export function TopNav({ active, onChange }: Props) {
  const { t } = useTranslation();

  return (
    <header className="topbar card">
      <div className="brand">
        <span className="logo" />
        <strong>{t("appName")}</strong>
      </div>
      <nav className="tabs">
        <button className={active === "download" ? "tab active" : "tab"} onClick={() => onChange("download")}>
          {t("tabDownload")}
        </button>
        <button className={active === "queue" ? "tab active" : "tab"} onClick={() => onChange("queue")}>
          {t("tabQueue")}
        </button>
        <button className={active === "settings" ? "tab active" : "tab"} onClick={() => onChange("settings")}>
          {t("tabSettings")}
        </button>
      </nav>
      <div className="toolbar-actions">
        <button className="button button-ghost">打开下载目录</button>
      </div>
    </header>
  );
}
