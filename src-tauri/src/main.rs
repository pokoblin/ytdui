#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod diagnostics;
mod runtime;
mod settings;

use std::path::PathBuf;
use std::sync::Arc;
use std::process::Stdio;
use tauri::Manager;
use tokio::process::Command;
use tokio::sync::RwLock;

use settings::model::AppSettings;

#[derive(Default)]
struct AppState {
  settings: Arc<RwLock<AppSettings>>,
}

fn resolve_default_download_dir() -> Option<PathBuf> {
  #[cfg(target_os = "macos")]
  {
    return dirs::video_dir().or_else(|| dirs::home_dir().map(|home| home.join("Movies")));
  }

  #[cfg(target_os = "windows")]
  {
    return dirs::video_dir().or_else(|| dirs::home_dir().map(|home| home.join("Videos")));
  }

  #[cfg(target_os = "linux")]
  {
    return dirs::download_dir().or_else(|| dirs::home_dir().map(|home| home.join("Downloads")));
  }

  #[allow(unreachable_code)]
  dirs::download_dir().or_else(dirs::home_dir)
}

async fn pick_folder(initial_dir: Option<String>) -> Result<Option<String>, String> {
  let selected = tokio::task::spawn_blocking(move || {
    let mut dialog = rfd::FileDialog::new();
    if let Some(dir) = initial_dir {
      let trimmed = dir.trim();
      if !trimmed.is_empty() {
        dialog = dialog.set_directory(trimmed);
      }
    }
    dialog.pick_folder()
  })
  .await
  .map_err(|e| format!("folder dialog task failed: {e}"))?;

  Ok(selected.map(|path| path.to_string_lossy().to_string()))
}

#[tauri::command]
async fn init_app(app: tauri::AppHandle, state: tauri::State<'_, AppState>) -> Result<(), String> {
  let requires_authorization = cfg!(target_os = "macos");
  let mut loaded = settings::store::load_settings(&app)
    .await
    .unwrap_or_default()
    .normalized();

  if loaded.download_dir.trim().is_empty() {
    if let Some(default_dir) = resolve_default_download_dir() {
      loaded.download_dir = default_dir.to_string_lossy().to_string();
      loaded.download_dir_authorized = !requires_authorization;
      settings::store::save_settings(&app, &loaded)
        .await
        .map_err(|e| e.to_string())?;
    }
  } else if !requires_authorization && !loaded.download_dir_authorized {
    loaded.download_dir_authorized = true;
    settings::store::save_settings(&app, &loaded)
      .await
      .map_err(|e| e.to_string())?;
  }
  let _ = runtime::binaries::prepare_binaries(&app);
  let mut guard = state.settings.write().await;
  *guard = loaded;
  Ok(())
}

#[tauri::command]
async fn get_settings(state: tauri::State<'_, AppState>) -> Result<AppSettings, String> {
  Ok(state.settings.read().await.clone())
}

#[tauri::command]
async fn update_settings(
  app: tauri::AppHandle,
  state: tauri::State<'_, AppState>,
  payload: AppSettings
) -> Result<(), String> {
  let normalized = payload.normalized();

  settings::store::save_settings(&app, &normalized)
    .await
    .map_err(|e| e.to_string())?;
  let mut guard = state.settings.write().await;
  *guard = normalized;
  Ok(())
}

#[tauri::command]
async fn choose_download_dir(
  app: tauri::AppHandle,
  state: tauri::State<'_, AppState>,
) -> Result<Option<String>, String> {
  let current = state.settings.read().await.clone();
  let initial_dir = if current.download_dir.trim().is_empty() {
    resolve_default_download_dir().map(|path| path.to_string_lossy().to_string())
  } else {
    Some(current.download_dir.clone())
  };
  let Some(path_string) = pick_folder(initial_dir).await? else {
    return Ok(None);
  };

  let mut next = current;
  next.download_dir = path_string.clone();
  next.download_dir_authorized = true;
  let next = next.normalized();

  settings::store::save_settings(&app, &next)
    .await
    .map_err(|e| e.to_string())?;

  let mut guard = state.settings.write().await;
  *guard = next;
  Ok(Some(path_string))
}

#[tauri::command]
async fn ensure_download_dir_authorized(
  app: tauri::AppHandle,
  state: tauri::State<'_, AppState>,
) -> Result<Option<String>, String> {
  let requires_authorization = cfg!(target_os = "macos");
  let mut next = state.settings.read().await.clone().normalized();

  if !requires_authorization {
    if next.download_dir.trim().is_empty() {
      if let Some(default_dir) = resolve_default_download_dir() {
        next.download_dir = default_dir.to_string_lossy().to_string();
      }
    }
    next.download_dir_authorized = true;
    let next = next.normalized();
    settings::store::save_settings(&app, &next)
      .await
      .map_err(|e| e.to_string())?;
    let mut guard = state.settings.write().await;
    *guard = next.clone();
    return if next.download_dir.trim().is_empty() {
      Ok(None)
    } else {
      Ok(Some(next.download_dir))
    };
  }

  if next.download_dir.trim().is_empty() {
    if let Some(default_dir) = resolve_default_download_dir() {
      next.download_dir = default_dir.to_string_lossy().to_string();
      next.download_dir_authorized = false;
    }
  }

  if !next.download_dir.trim().is_empty() && next.download_dir_authorized {
    return Ok(Some(next.download_dir));
  }

  let initial_dir = if next.download_dir.trim().is_empty() {
    None
  } else {
    Some(next.download_dir.clone())
  };
  let Some(selected) = pick_folder(initial_dir).await? else {
    return Ok(None);
  };

  next.download_dir = selected.clone();
  next.download_dir_authorized = true;
  let next = next.normalized();

  settings::store::save_settings(&app, &next)
    .await
    .map_err(|e| e.to_string())?;

  let mut guard = state.settings.write().await;
  *guard = next;
  Ok(Some(selected))
}

#[tauri::command]
async fn export_diagnostics(app: tauri::AppHandle) -> Result<String, String> {
  diagnostics::exporter::export_diagnostics_zip(&app).await
}

#[tauri::command]
async fn get_binary_status(app: tauri::AppHandle) -> Result<runtime::binaries::BinaryStatus, String> {
  runtime::binaries::prepare_binaries(&app)
}

#[tauri::command]
async fn open_external_url(url: String) -> Result<(), String> {
  if !(url.starts_with("https://") || url.starts_with("http://") || url.starts_with("mailto:")) {
    return Err("unsupported url scheme".to_string());
  }

  #[cfg(target_os = "macos")]
  {
    Command::new("open")
      .arg(&url)
      .stdout(Stdio::null())
      .stderr(Stdio::null())
      .spawn()
      .map_err(|e| format!("open url failed: {e}"))?;
  }

  #[cfg(target_os = "linux")]
  {
    Command::new("xdg-open")
      .arg(&url)
      .stdout(Stdio::null())
      .stderr(Stdio::null())
      .spawn()
      .map_err(|e| format!("open url failed: {e}"))?;
  }

  #[cfg(target_os = "windows")]
  {
    Command::new("cmd")
      .args(["/C", "start", "", &url])
      .stdout(Stdio::null())
      .stderr(Stdio::null())
      .spawn()
      .map_err(|e| format!("open url failed: {e}"))?;
  }

  Ok(())
}

fn main() {
  tauri::Builder::default()
    .setup(|app| {
      app.manage(AppState {
        settings: Arc::new(RwLock::new(AppSettings::default())),
      });
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      init_app,
      get_settings,
      update_settings,
      choose_download_dir,
      ensure_download_dir_authorized,
      export_diagnostics,
      get_binary_status,
      open_external_url,
      commands::tasks::enqueue_tasks,
      commands::tasks::start_download,
      commands::tasks::cancel_task,
      commands::tasks::open_download_dir,
      commands::tasks::delete_task,
      commands::tasks::get_task_log,
      commands::tasks::retry_task,
      commands::tasks::fetch_formats,
      commands::tasks::parse_urls
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
