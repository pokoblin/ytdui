use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::AppHandle;
use tauri::Manager;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BinaryStatus {
  pub yt_dlp_path: String,
  pub ffmpeg_path: String,
  pub yt_dlp_exists: bool,
  pub ffmpeg_exists: bool,
}

fn platform_dir() -> &'static str {
  match (std::env::consts::OS, std::env::consts::ARCH) {
    ("macos", "aarch64") => "macos-aarch64",
    ("macos", "x86_64") => "macos-x86_64",
    ("windows", "x86_64") => "windows-x86_64",
    ("linux", "x86_64") => "linux-x86_64",
    _ => "unknown",
  }
}

fn exe_name(base: &str) -> String {
  if cfg!(target_os = "windows") {
    format!("{base}.exe")
  } else {
    base.to_string()
  }
}

fn dev_binary_path(base: &str) -> PathBuf {
  Path::new(env!("CARGO_MANIFEST_DIR"))
    .join("bin")
    .join(platform_dir())
    .join(exe_name(base))
}

fn find_in_path(base: &str) -> Option<PathBuf> {
  let cmd = if cfg!(target_os = "windows") { "where" } else { "which" };
  let output = std::process::Command::new(cmd).arg(base).output().ok()?;
  if !output.status.success() {
    return None;
  }
  let stdout = String::from_utf8_lossy(&output.stdout);
  let first = stdout.lines().next()?.trim();
  if first.is_empty() {
    None
  } else {
    Some(PathBuf::from(first))
  }
}

fn prod_binary_path(app: &AppHandle, base: &str) -> Result<PathBuf, String> {
  let resource_dir = app
    .path()
    .resource_dir()
    .map_err(|e| format!("resolve resource_dir failed: {e}"))?;
  let binary_name = exe_name(base);

  let mut candidates: Vec<PathBuf> = vec![
    resource_dir.join("bin").join(platform_dir()).join(&binary_name),
    resource_dir
      .join("resources")
      .join("bin")
      .join(platform_dir())
      .join(&binary_name),
  ];

  if let Ok(current_exe) = std::env::current_exe() {
    if let Some(exe_dir) = current_exe.parent() {
      candidates.push(exe_dir.join("bin").join(platform_dir()).join(&binary_name));
      candidates.push(
        exe_dir
          .join("resources")
          .join("bin")
          .join(platform_dir())
          .join(&binary_name),
      );
    }
  }

  if let Some(found) = candidates.iter().find(|path| path.exists()) {
    return Ok(found.clone());
  }

  // Fall back to the first candidate to preserve the previous error path when nothing exists.
  Ok(candidates
    .into_iter()
    .next()
    .unwrap_or_else(|| PathBuf::from(binary_name)))
}

pub fn resolve_binary_path(app: &AppHandle, base: &str) -> Result<PathBuf, String> {
  if cfg!(debug_assertions) {
    let dev = dev_binary_path(base);
    if dev.exists() {
      return Ok(dev);
    }
    if let Some(found) = find_in_path(base) {
      return Ok(found);
    }
    return Ok(dev);
  }
  prod_binary_path(app, base)
}

#[cfg(unix)]
fn ensure_executable(path: &Path) -> Result<(), String> {
  use std::os::unix::fs::PermissionsExt;
  let metadata = std::fs::metadata(path).map_err(|e| format!("metadata error: {e}"))?;
  let mut perms = metadata.permissions();
  let mode = perms.mode();
  if mode & 0o111 == 0 {
    perms.set_mode(mode | 0o755);
    std::fs::set_permissions(path, perms).map_err(|e| format!("set_permissions error: {e}"))?;
  }
  Ok(())
}

#[cfg(not(unix))]
fn ensure_executable(_path: &Path) -> Result<(), String> {
  Ok(())
}

pub fn prepare_binaries(app: &AppHandle) -> Result<BinaryStatus, String> {
  let yt_dlp = resolve_binary_path(app, "yt-dlp")?;
  let ffmpeg = resolve_binary_path(app, "ffmpeg")?;

  let yt_exists = yt_dlp.exists();
  let ff_exists = ffmpeg.exists();

  if yt_exists {
    ensure_executable(&yt_dlp)?;
  }
  if ff_exists {
    ensure_executable(&ffmpeg)?;
  }

  Ok(BinaryStatus {
    yt_dlp_path: yt_dlp.to_string_lossy().to_string(),
    ffmpeg_path: ffmpeg.to_string_lossy().to_string(),
    yt_dlp_exists: yt_exists,
    ffmpeg_exists: ff_exists,
  })
}

pub fn ensure_ready(app: &AppHandle) -> Result<BinaryStatus, String> {
  let status = prepare_binaries(app)?;
  if !status.yt_dlp_exists {
    return Err(format!("yt-dlp binary not found: {}", status.yt_dlp_path));
  }
  if !status.ffmpeg_exists {
    return Err(format!("ffmpeg binary not found: {}", status.ffmpeg_path));
  }
  Ok(status)
}
