use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
  #[serde(default)]
  pub download_dir: String,
  #[serde(default)]
  pub download_dir_authorized: bool,
  #[serde(default = "default_language")]
  pub language: String,
  #[serde(default = "default_theme_mode")]
  pub theme_mode: String,
  #[serde(default = "default_concurrent_downloads")]
  pub concurrent_downloads: u8,
  #[serde(default = "default_filename_template")]
  pub filename_template: String,
  #[serde(default)]
  pub embed_subtitle_by_default: bool,
  #[serde(default = "default_multi_audio_languages")]
  pub multi_audio_languages: Vec<String>,
  #[serde(default)]
  pub audio_only_auto_mp3: bool,
  #[serde(default)]
  pub prefer_audio_only: bool,
  #[serde(default = "default_video_quality")]
  pub default_video_quality: String,
  #[serde(default)]
  pub cookies: String,
  #[serde(default)]
  pub proxy_url: String,
}

fn default_language() -> String {
  "auto".to_string()
}

fn default_theme_mode() -> String {
  "auto".to_string()
}

fn default_concurrent_downloads() -> u8 {
  2
}

fn default_filename_template() -> String {
  "{title}_{id}".to_string()
}

fn default_video_quality() -> String {
  "best".to_string()
}

fn default_multi_audio_languages() -> Vec<String> {
  vec!["default".to_string()]
}

impl Default for AppSettings {
  fn default() -> Self {
    Self {
      download_dir: String::new(),
      download_dir_authorized: false,
      language: default_language(),
      theme_mode: default_theme_mode(),
      concurrent_downloads: default_concurrent_downloads(),
      filename_template: default_filename_template(),
      embed_subtitle_by_default: false,
      multi_audio_languages: default_multi_audio_languages(),
      audio_only_auto_mp3: false,
      prefer_audio_only: false,
      default_video_quality: default_video_quality(),
      cookies: String::new(),
      proxy_url: String::new(),
    }
  }
}

impl AppSettings {
  pub fn normalized(mut self) -> Self {
    if self.download_dir.trim().is_empty() {
      self.download_dir.clear();
    }

    if !matches!(
      self.language.as_str(),
      "auto" | "zh-CN" | "zh-TW" | "en-US" | "ja-JP" | "ko-KR" | "es-ES"
    ) {
      self.language = "auto".to_string();
    }

    if !matches!(self.theme_mode.as_str(), "auto" | "light" | "dark") {
      self.theme_mode = "auto".to_string();
    }

    if !(1..=5).contains(&self.concurrent_downloads) {
      self.concurrent_downloads = 2;
    }

    if self.filename_template.trim().is_empty() {
      self.filename_template = "{title}_{id}".to_string();
    }

    if !matches!(
      self.default_video_quality.as_str(),
      "best" | "8k" | "4k" | "1080p" | "720p"
    ) {
      self.default_video_quality = "best".to_string();
    }

    let mut normalized_languages = Vec::new();
    for language in &self.multi_audio_languages {
      let mut lower = language.trim().to_ascii_lowercase();
      if lower == "zh" {
        lower = "zh-hans".to_string();
      }
      if !matches!(
        lower.as_str(),
        "default" | "all_existing" | "en" | "ja" | "ko" | "zh-hans" | "zh-hant" | "es" | "fr" | "de" | "pt" | "ru" | "ar" | "hi"
      ) {
        continue;
      }
      if lower == "all_existing" {
        normalized_languages = vec!["all_existing".to_string()];
        break;
      }
      if lower == "default" {
        continue;
      }
      if !normalized_languages.contains(&lower) {
        normalized_languages.push(lower);
      }
    }
    if !normalized_languages.contains(&"all_existing".to_string()) {
      normalized_languages.insert(0, "default".to_string());
    }
    if normalized_languages.is_empty() {
      normalized_languages.push("default".to_string());
    }
    self.multi_audio_languages = normalized_languages;

    self.cookies = self
      .cookies
      .replace("\r\n", "\n")
      .replace('\r', "\n")
      .trim()
      .to_string();

    self.proxy_url = self.proxy_url.trim().to_string();
    if !self.proxy_url.is_empty() {
      let lower = self.proxy_url.to_ascii_lowercase();
      let valid = lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("socks5://")
        || lower.starts_with("socks5h://");
      if !valid {
        self.proxy_url.clear();
      }
    }

    self
  }
}
