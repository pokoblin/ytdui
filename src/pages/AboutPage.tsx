import { invoke } from "@tauri-apps/api/core";
import { useTranslation } from "react-i18next";
import { APP_VERSION } from "@/version";

function openExternalUrl(url: string) {
  void invoke("open_external_url", { url });
}

export function AboutPage() {
  const { t } = useTranslation();
  return (
    <section className="about-page card">
      <p className="about-headline">{t("aboutHeadline", { version: APP_VERSION })}</p>
      <p className="about-text">{t("aboutIntro")}</p>
      <p className="about-text">{t("aboutOpenSourceHeading")}</p>
      <ul className="about-list">
        <li>
          <button className="about-link" onClick={() => openExternalUrl("https://rust-lang.org/")}>
            Rust
          </button>
        </li>
        <li>
          <button className="about-link" onClick={() => openExternalUrl("https://github.com/tauri-apps/tauri")}>
            Tauri
          </button>
        </li>
        <li>
          <button className="about-link" onClick={() => openExternalUrl("https://github.com/yt-dlp/yt-dlp")}>
            yt-dlp
          </button>
        </li>
        <li>
          <button className="about-link" onClick={() => openExternalUrl("https://github.com/FFmpeg/FFmpeg")}>
            ffmpeg
          </button>
        </li>
      </ul>
      <p className="about-text">
        {t("aboutCodeOpenSourcePrefix")}{" "}
        <button className="about-link" onClick={() => openExternalUrl("https://github.com/pokoblin/ytdui")}>
          Github
        </button>
        {t("aboutCodeOpenSourceSuffix")}
      </p>
      <p className="about-text">
        {t("contactEmail")} cafuned@gmail.com
      </p>
    </section>
  );
}
