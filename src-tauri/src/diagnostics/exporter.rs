use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Manager};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

use crate::commands;
use crate::runtime;
use crate::settings;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RuntimeInfo {
  exported_at_unix_ms: u128,
  os: String,
  arch: String,
  app_version: String,
  tauri_env: String,
}

fn now_unix_ms() -> u128 {
  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap_or_default()
    .as_millis()
}

fn default_filename() -> String {
  format!("ytdui-diagnostics-{}.zip", now_unix_ms())
}

fn select_export_path() -> Option<PathBuf> {
  rfd::FileDialog::new()
    .set_file_name(&default_filename())
    .save_file()
}

fn add_bytes(zip: &mut ZipWriter<File>, name: &str, bytes: &[u8]) -> Result<(), String> {
  let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
  zip
    .start_file(name, options)
    .map_err(|e| format!("zip start_file failed ({name}): {e}"))?;
  zip
    .write_all(bytes)
    .map_err(|e| format!("zip write failed ({name}): {e}"))?;
  Ok(())
}

fn add_file_if_exists(zip: &mut ZipWriter<File>, src: &Path, name: &str) -> Result<(), String> {
  if !src.exists() || !src.is_file() {
    return Ok(());
  }
  let mut file = File::open(src).map_err(|e| format!("open file failed ({}): {e}", src.display()))?;
  let mut buf = Vec::new();
  file
    .read_to_end(&mut buf)
    .map_err(|e| format!("read file failed ({}): {e}", src.display()))?;
  add_bytes(zip, name, &buf)
}

pub async fn export_diagnostics_zip(app: &AppHandle) -> Result<String, String> {
  let export_path = tokio::task::spawn_blocking(select_export_path)
    .await
    .map_err(|e| format!("select export path failed: {e}"))?
    .ok_or_else(|| "导出已取消".to_string())?;

  let file = File::create(&export_path)
    .map_err(|e| format!("create diagnostics zip failed ({}): {e}", export_path.display()))?;
  let mut zip = ZipWriter::new(file);

  let runtime_info = RuntimeInfo {
    exported_at_unix_ms: now_unix_ms(),
    os: std::env::consts::OS.to_string(),
    arch: std::env::consts::ARCH.to_string(),
    app_version: app.package_info().version.to_string(),
    tauri_env: if cfg!(debug_assertions) {
      "debug".to_string()
    } else {
      "release".to_string()
    },
  };

  let runtime_json = serde_json::to_vec_pretty(&runtime_info)
    .map_err(|e| format!("serialize runtime_info failed: {e}"))?;
  add_bytes(&mut zip, "runtime_info.json", &runtime_json)?;

  let settings = settings::store::load_settings(app)
    .await
    .unwrap_or_default()
    .normalized();
  let settings_json = serde_json::to_vec_pretty(&settings)
    .map_err(|e| format!("serialize settings failed: {e}"))?;
  add_bytes(&mut zip, "settings.json", &settings_json)?;

  let binary_status = runtime::binaries::prepare_binaries(app)
    .map_err(|e| format!("prepare binaries failed: {e}"))?;
  let binaries_json = serde_json::to_vec_pretty(&binary_status)
    .map_err(|e| format!("serialize binaries failed: {e}"))?;
  add_bytes(&mut zip, "binaries_status.json", &binaries_json)?;

  if let Ok(log_dir) = app.path().app_log_dir() {
    if let Ok(entries) = fs::read_dir(&log_dir) {
      for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("log") {
          if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
            let archive_name = format!("logs/{name}");
            add_file_if_exists(&mut zip, &path, &archive_name)?;
          }
        }
      }
    }
  }

  let task_summary = commands::tasks::diagnostics_summary_snapshot().await;
  let notes = serde_json::json!({
    "tasksSummary": task_summary,
    "hint": "frontend persisted tasks are in browser storage",
    "note": "tasksSummary contains tasks observed by current app runtime"
  });
  let notes_json = serde_json::to_vec_pretty(&notes)
    .map_err(|e| format!("serialize notes failed: {e}"))?;
  add_bytes(&mut zip, "notes.json", &notes_json)?;

  zip.finish().map_err(|e| format!("finalize diagnostics zip failed: {e}"))?;

  Ok(export_path.to_string_lossy().to_string())
}
