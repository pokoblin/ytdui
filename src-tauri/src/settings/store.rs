use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use super::model::AppSettings;

async fn settings_path(app: &AppHandle) -> Result<PathBuf, String> {
  let dir = app
    .path()
    .app_config_dir()
    .map_err(|e| format!("app_config_dir error: {e}"))?;
  std::fs::create_dir_all(&dir).map_err(|e| format!("create_dir_all error: {e}"))?;
  Ok(dir.join("settings.json"))
}

pub async fn load_settings(app: &AppHandle) -> Result<AppSettings, String> {
  let path = settings_path(app).await?;
  if !path.exists() {
    return Ok(AppSettings::default());
  }
  let content = std::fs::read_to_string(path).map_err(|e| format!("read settings failed: {e}"))?;
  serde_json::from_str(&content).map_err(|e| format!("parse settings failed: {e}"))
}

pub async fn save_settings(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
  let path = settings_path(app).await?;
  let text = serde_json::to_string_pretty(settings).map_err(|e| format!("serialize failed: {e}"))?;
  std::fs::write(path, text).map_err(|e| format!("write settings failed: {e}"))
}
