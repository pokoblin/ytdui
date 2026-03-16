use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::{mpsc, watch, Notify, RwLock};
use tokio::time::sleep;

use crate::commands::{cleanup, progress_parser};
use crate::runtime::binaries;
use crate::settings;

static TASK_CANCEL: Lazy<RwLock<HashMap<String, watch::Sender<bool>>>> =
  Lazy::new(|| RwLock::new(HashMap::new()));
static TASK_PAYLOADS: Lazy<RwLock<HashMap<String, StartDownloadPayload>>> =
  Lazy::new(|| RwLock::new(HashMap::new()));
static TASK_RUNTIME: Lazy<RwLock<HashMap<String, TaskRuntimeInfo>>> =
  Lazy::new(|| RwLock::new(HashMap::new()));
static TASK_OUTPUT_FILES: Lazy<RwLock<HashMap<String, Vec<String>>>> =
  Lazy::new(|| RwLock::new(HashMap::new()));
static TASK_FILE_MANIFEST: Lazy<RwLock<HashMap<String, Vec<String>>>> =
  Lazy::new(|| RwLock::new(HashMap::new()));
static TASK_LOG_LINES: Lazy<RwLock<HashMap<String, Vec<String>>>> =
  Lazy::new(|| RwLock::new(HashMap::new()));
static TASK_TEMP_DIRS: Lazy<RwLock<HashMap<String, String>>> =
  Lazy::new(|| RwLock::new(HashMap::new()));
static ACTIVE_DOWNLOADS: Lazy<AtomicUsize> = Lazy::new(|| AtomicUsize::new(0));
static TASK_ID_SEQ: Lazy<AtomicUsize> = Lazy::new(|| AtomicUsize::new(1));
static DOWNLOAD_SLOT_NOTIFY: Lazy<Notify> = Lazy::new(Notify::new);
const MAX_LOG_LINES_PER_TASK: usize = 2000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnqueuePayload {
  pub urls: Vec<String>,
  pub mode: String,
  #[serde(default = "default_ui_language")]
  pub ui_language: String,
  pub export_mp3: bool,
  pub subtitle_enabled: bool,
  pub selected_video_format_id: Option<String>,
  pub selected_audio_format_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormatItem {
  pub id: String,
  pub ext: String,
  pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartDownloadPayload {
  pub url: String,
  pub mode: String,
  #[serde(default = "default_ui_language")]
  pub ui_language: String,
  pub export_mp3: bool,
  pub subtitle_enabled: bool,
  pub selected_video_format_id: Option<String>,
  pub selected_audio_format_id: Option<String>,
}

fn default_ui_language() -> String {
  "en-US".to_string()
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TaskStatusEvent {
  task_id: String,
  status: String,
  message: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct TaskProgressEvent {
  pub(super) task_id: String,
  pub(super) percent: f32,
  pub(super) speed: Option<String>,
  pub(super) eta: Option<String>,
  pub(super) playlist_completed: Option<u32>,
  pub(super) playlist_total: Option<u32>,
  pub(super) raw: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TaskMetaEvent {
  task_id: String,
  title: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskRuntimeInfo {
  pub task_id: String,
  pub url: String,
  pub status: String,
  pub message: Option<String>,
  pub created_at_unix_ms: u128,
  pub updated_at_unix_ms: u128,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskSummarySnapshot {
  pub total_tasks: usize,
  pub status_counts: HashMap<String, usize>,
  pub recent_failed: Vec<TaskRuntimeInfo>,
  pub recent_tasks: Vec<TaskRuntimeInfo>,
}

enum TaskExit {
  Done,
  Failed(String),
  Canceled,
}

struct DownloadSlotPermit;

impl Drop for DownloadSlotPermit {
  fn drop(&mut self) {
    ACTIVE_DOWNLOADS.fetch_sub(1, Ordering::SeqCst);
    DOWNLOAD_SLOT_NOTIFY.notify_one();
  }
}

fn build_task_id() -> String {
  let now = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap_or_default()
    .as_millis();
  let seq = TASK_ID_SEQ.fetch_add(1, Ordering::SeqCst);
  format!("task-{now}-{seq}")
}

fn now_unix_ms() -> u128 {
  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap_or_default()
    .as_millis()
}

async fn update_runtime_status(
  task_id: &str,
  status: &str,
  message: Option<String>,
  maybe_url: Option<String>,
) {
  let mut map = TASK_RUNTIME.write().await;
  let entry = map.entry(task_id.to_string()).or_insert_with(|| TaskRuntimeInfo {
    task_id: task_id.to_string(),
    url: maybe_url.clone().unwrap_or_default(),
    status: status.to_string(),
    message: None,
    created_at_unix_ms: now_unix_ms(),
    updated_at_unix_ms: now_unix_ms(),
  });

  if entry.url.is_empty() {
    if let Some(url) = maybe_url {
      entry.url = url;
    }
  }

  entry.status = status.to_string();
  entry.message = message;
  entry.updated_at_unix_ms = now_unix_ms();
}

fn emit_status(app: &AppHandle, task_id: &str, status: &str, message: Option<String>) {
  let task_id_for_state = task_id.to_string();
  let status_for_state = status.to_string();
  let message_for_state = message.clone();
  tokio::spawn(async move {
    update_runtime_status(&task_id_for_state, &status_for_state, message_for_state, None).await;
  });

  let payload = TaskStatusEvent {
    task_id: task_id.to_string(),
    status: status.to_string(),
    message,
  };
  let _ = app.emit("task-status-changed", payload);
}

fn emit_task_meta(app: &AppHandle, task_id: &str, title: Option<String>) {
  let payload = TaskMetaEvent {
    task_id: task_id.to_string(),
    title,
  };
  let _ = app.emit("task-meta-updated", payload);
}

pub async fn diagnostics_summary_snapshot() -> TaskSummarySnapshot {
  let map = TASK_RUNTIME.read().await;
  let mut values: Vec<TaskRuntimeInfo> = map.values().cloned().collect();
  values.sort_by(|a, b| b.updated_at_unix_ms.cmp(&a.updated_at_unix_ms));

  let mut status_counts: HashMap<String, usize> = HashMap::new();
  for item in &values {
    *status_counts.entry(item.status.clone()).or_insert(0) += 1;
  }

  let recent_failed = values
    .iter()
    .filter(|t| t.status == "failed")
    .take(20)
    .cloned()
    .collect::<Vec<_>>();

  let recent_tasks = values.iter().take(50).cloned().collect::<Vec<_>>();

  TaskSummarySnapshot {
    total_tasks: values.len(),
    status_counts,
    recent_failed,
    recent_tasks,
  }
}

fn map_template_to_ytdlp(template: &str) -> String {
  template
    .replace("{title}", "%(title|)s")
    .replace("{upload_date}", "%(upload_date|)s")
    .replace("{id}", "%(id|)s")
    .replace("{uploader}", "%(uploader|)s")
    .replace("{resolution}", "%(resolution|)s")
    .replace("{ext}", "%(ext|)s")
}

fn video_quality_max_height(quality: &str) -> Option<u16> {
  match quality {
    "8k" => Some(4320),
    "4k" => Some(2160),
    "1080p" => Some(1080),
    "720p" => Some(720),
    _ => None,
  }
}

fn default_video_format(default_video_quality: &str, selected_audio_format_id: Option<&str>) -> String {
  let audio = selected_audio_format_id.unwrap_or("ba");
  if let Some(max_height) = video_quality_max_height(default_video_quality) {
    return format!(
      "bv*[height<={max_height}]+{audio}/b[height<={max_height}]/best[height<={max_height}]"
    );
  }

  format!("bv*+{audio}/b/best")
}

fn build_multi_audio_selector(languages: &[String], include_default_track: bool) -> Option<String> {
  let mut normalized_seen = Vec::new();
  let mut selectors = Vec::new();
  if include_default_track {
    normalized_seen.push("default".to_string());
    selectors.push("ba".to_string());
  }
  for language in languages {
    let raw = language.trim();
    let lower = raw.to_ascii_lowercase();
    if lower.is_empty() || lower == "default" || lower == "all_existing" {
      continue;
    }
    if normalized_seen.contains(&lower) {
      continue;
    }
    normalized_seen.push(lower);
    selectors.push(format!("ba[language={raw}]"));
  }

  if selectors.is_empty() {
    return None;
  }

  Some(selectors.join("+"))
}

fn default_video_format_with_multi_audio(default_video_quality: &str, audio_selector: &str) -> String {
  if let Some(max_height) = video_quality_max_height(default_video_quality) {
    return format!("bv*[height<={max_height}]+{audio_selector}");
  }

  format!("bv*+{audio_selector}")
}

fn language_to_iso639_2(language: &str) -> &'static str {
  let normalized = normalize_language_code(language);
  if normalized.starts_with("en") {
    return "eng";
  }
  if normalized.starts_with("ja") {
    return "jpn";
  }
  if normalized.starts_with("ko") {
    return "kor";
  }
  if normalized.starts_with("zh") {
    return "zho";
  }
  if normalized.starts_with("es") {
    return "spa";
  }
  if normalized.starts_with("fr") {
    return "fra";
  }
  if normalized.starts_with("de") {
    return "deu";
  }
  if normalized.starts_with("pt") {
    return "por";
  }
  if normalized.starts_with("ru") {
    return "rus";
  }
  if normalized.starts_with("ar") {
    return "ara";
  }
  if normalized.starts_with("hi") {
    return "hin";
  }
  "und"
}

fn language_display_name(language: &str) -> &'static str {
  let normalized = normalize_language_code(language);
  if normalized.starts_with("en") {
    return "English";
  }
  if normalized.starts_with("ja") {
    return "Japanese";
  }
  if normalized.starts_with("ko") {
    return "Korean";
  }
  if normalized.starts_with("zh-hant") || normalized.starts_with("zh-tw") || normalized.starts_with("zh-hk") || normalized.starts_with("zh-mo") {
    return "Chinese-Traditional";
  }
  if normalized.starts_with("zh") {
    return "Chinese-Simplified";
  }
  if normalized.starts_with("es") {
    return "Spanish";
  }
  if normalized.starts_with("fr") {
    return "French";
  }
  if normalized.starts_with("de") {
    return "German";
  }
  if normalized.starts_with("pt") {
    return "Portuguese";
  }
  if normalized.starts_with("ru") {
    return "Russian";
  }
  if normalized.starts_with("ar") {
    return "Arabic";
  }
  if normalized.starts_with("hi") {
    return "Hindi";
  }
  "Unknown"
}

fn normalize_ui_language(ui_language: &str) -> &'static str {
  let lower = ui_language.trim().to_ascii_lowercase();
  if lower.starts_with("zh-tw") || lower.starts_with("zh-hk") || lower.starts_with("zh-mo") {
    return "zh-TW";
  }
  if lower.starts_with("zh") {
    return "zh-CN";
  }
  if lower.starts_with("ja") {
    return "ja-JP";
  }
  if lower.starts_with("ko") {
    return "ko-KR";
  }
  if lower.starts_with("es") {
    return "es-ES";
  }
  "en-US"
}

fn language_display_name_localized(language: &str, ui_language: &str) -> &'static str {
  let normalized = normalize_language_code(language);
  let key = if normalized.starts_with("en") {
    "en"
  } else if normalized.starts_with("ja") {
    "ja"
  } else if normalized.starts_with("ko") {
    "ko"
  } else if normalized.starts_with("zh-hant")
    || normalized.starts_with("zh-tw")
    || normalized.starts_with("zh-hk")
    || normalized.starts_with("zh-mo")
  {
    "zh-hant"
  } else if normalized.starts_with("zh") {
    "zh-hans"
  } else if normalized.starts_with("es") {
    "es"
  } else if normalized.starts_with("fr") {
    "fr"
  } else if normalized.starts_with("de") {
    "de"
  } else if normalized.starts_with("pt") {
    "pt"
  } else if normalized.starts_with("ru") {
    "ru"
  } else if normalized.starts_with("ar") {
    "ar"
  } else if normalized.starts_with("hi") {
    "hi"
  } else {
    "unknown"
  };

  match normalize_ui_language(ui_language) {
    "zh-CN" => match key {
      "en" => "英语",
      "ja" => "日语",
      "ko" => "韩语",
      "zh-hans" => "简体中文",
      "zh-hant" => "繁体中文",
      "es" => "西班牙语",
      "fr" => "法语",
      "de" => "德语",
      "pt" => "葡萄牙语",
      "ru" => "俄语",
      "ar" => "阿拉伯语",
      "hi" => "印地语",
      _ => "未知",
    },
    "zh-TW" => match key {
      "en" => "英語",
      "ja" => "日語",
      "ko" => "韓語",
      "zh-hans" => "簡體中文",
      "zh-hant" => "繁體中文",
      "es" => "西班牙語",
      "fr" => "法語",
      "de" => "德語",
      "pt" => "葡萄牙語",
      "ru" => "俄語",
      "ar" => "阿拉伯語",
      "hi" => "印地語",
      _ => "未知",
    },
    "ja-JP" => match key {
      "en" => "英語",
      "ja" => "日本語",
      "ko" => "韓国語",
      "zh-hans" => "中国語（簡体）",
      "zh-hant" => "中国語（繁体）",
      "es" => "スペイン語",
      "fr" => "フランス語",
      "de" => "ドイツ語",
      "pt" => "ポルトガル語",
      "ru" => "ロシア語",
      "ar" => "アラビア語",
      "hi" => "ヒンディー語",
      _ => "不明",
    },
    "ko-KR" => match key {
      "en" => "영어",
      "ja" => "일본어",
      "ko" => "한국어",
      "zh-hans" => "중국어(간체)",
      "zh-hant" => "중국어(번체)",
      "es" => "스페인어",
      "fr" => "프랑스어",
      "de" => "독일어",
      "pt" => "포르투갈어",
      "ru" => "러시아어",
      "ar" => "아랍어",
      "hi" => "힌디어",
      _ => "알 수 없음",
    },
    "es-ES" => match key {
      "en" => "Inglés",
      "ja" => "Japonés",
      "ko" => "Coreano",
      "zh-hans" => "Chino (simplificado)",
      "zh-hant" => "Chino (tradicional)",
      "es" => "Español",
      "fr" => "Francés",
      "de" => "Alemán",
      "pt" => "Portugués",
      "ru" => "Ruso",
      "ar" => "Árabe",
      "hi" => "Hindi",
      _ => "Desconocido",
    },
    _ => language_display_name(language),
  }
}

fn build_audio_metadata_postprocessor_args(
  default_language: Option<&str>,
  extra_languages: &[String],
  ui_language: &str,
) -> Option<String> {
  let mut tracks = Vec::new();
  if let Some(language) = default_language {
    tracks.push(language.to_string());
  }
  tracks.extend(extra_languages.iter().cloned());

  if tracks.len() <= 1 {
    return None;
  }

  let mut args = Vec::new();
  for (index, language) in tracks.iter().enumerate() {
    args.push(format!(
      "-metadata:s:a:{index} language={}",
      language_to_iso639_2(language)
    ));
    args.push(format!(
      "-metadata:s:a:{index} title={}",
      language_display_name_localized(language, ui_language)
    ));
  }

  Some(args.join(" "))
}

fn default_audio_only_format(export_mp3: bool) -> &'static str {
  if export_mp3 {
    "ba/bestaudio"
  } else {
    "ba[ext=m4a]/ba/bestaudio"
  }
}

fn parse_kbps_value(value: &Value) -> Option<u32> {
  match value {
    Value::Number(n) => n.as_f64().map(|v| v.round() as u32),
    Value::String(s) => s.trim().parse::<f64>().ok().map(|v| v.round() as u32),
    _ => None,
  }
}

fn select_source_audio_bitrate_kbps(info: &Value, selected_audio_format_id: Option<&str>) -> Option<u32> {
  let formats = info.get("formats")?.as_array()?;

  if let Some(selected_id) = selected_audio_format_id {
    for format in formats {
      let format_id = format.get("format_id")?.as_str()?;
      if format_id != selected_id {
        continue;
      }
      if let Some(abr) = format.get("abr").and_then(parse_kbps_value) {
        return Some(abr.clamp(64, 320));
      }
    }
  }

  let best_audio_only = formats
    .iter()
    .filter(|format| {
      let acodec = format.get("acodec").and_then(Value::as_str).unwrap_or_default();
      let vcodec = format.get("vcodec").and_then(Value::as_str).unwrap_or_default();
      acodec != "none" && vcodec == "none"
    })
    .filter_map(|format| format.get("abr").and_then(parse_kbps_value))
    .max();

  if let Some(abr) = best_audio_only {
    return Some(abr.clamp(64, 320));
  }

  info
    .get("abr")
    .and_then(parse_kbps_value)
    .map(|abr| abr.clamp(64, 320))
}

async fn resolve_source_audio_bitrate_kbps(
  yt_dlp_path: &str,
  url: &str,
  selected_audio_format_id: Option<&str>,
  cookies: &str,
  proxy_url: &str,
) -> Option<u32> {
  let mut cmd = Command::new(yt_dlp_path);
  hide_windows_console(&mut cmd);
  cmd.arg("--dump-single-json")
    .arg("--no-warnings")
    .arg("--no-playlist")
    .arg(url)
    .stdout(Stdio::piped())
    .stderr(Stdio::null());

  append_cookies(&mut cmd, cookies, None);
  append_proxy_arg(&mut cmd, proxy_url);

  let output = cmd.output().await.ok()?;
  if !output.status.success() {
    return None;
  }

  let info: Value = serde_json::from_slice(&output.stdout).ok()?;
  select_source_audio_bitrate_kbps(&info, selected_audio_format_id)
}

fn normalize_language_code(raw: &str) -> String {
  raw.trim().to_ascii_lowercase()
}

fn language_matches(requested: &str, available: &str) -> bool {
  if requested == "zh-hans" {
    return matches!(available, "zh-hans" | "zh-cn" | "zh-sg")
      || available.starts_with("zh-hans-")
      || available.starts_with("zh-cn-")
      || available.starts_with("zh-sg-");
  }
  if requested == "zh-hant" {
    return matches!(available, "zh-hant" | "zh-tw" | "zh-hk" | "zh-mo")
      || available.starts_with("zh-hant-")
      || available.starts_with("zh-tw-")
      || available.starts_with("zh-hk-")
      || available.starts_with("zh-mo-");
  }
  requested == available
    || available.starts_with(&format!("{requested}-"))
    || requested.starts_with(&format!("{available}-"))
}

fn parse_available_audio_languages(info: &Value) -> Vec<String> {
  let mut normalized_seen = Vec::new();
  let mut out = Vec::new();
  let Some(formats) = info.get("formats").and_then(Value::as_array) else {
    return out;
  };

  for format in formats {
    let acodec = format.get("acodec").and_then(Value::as_str).unwrap_or_default();
    if acodec == "none" {
      continue;
    }
    let Some(language) = format.get("language").and_then(Value::as_str) else {
      continue;
    };
    let normalized = normalize_language_code(language);
    if normalized.is_empty() || normalized_seen.contains(&normalized) {
      continue;
    }
    normalized_seen.push(normalized);
    out.push(language.trim().to_string());
  }

  out
}

fn parse_i64_value(value: &Value) -> Option<i64> {
  match value {
    Value::Number(n) => n.as_i64(),
    Value::String(s) => s.trim().parse::<i64>().ok(),
    _ => None,
  }
}

#[derive(Debug, Clone)]
struct ResolvedAudioTrack {
  format_id: String,
  language: String,
  display_name: String,
}

fn normalize_track_label(raw: &str) -> String {
  raw
    .trim()
    .to_ascii_lowercase()
    .replace([' ', '_', '-'], "")
}

fn trim_quality_suffix(raw: &str) -> String {
  let trimmed = raw.trim();
  if trimmed.is_empty() {
    return String::new();
  }

  let parts = trimmed.split(',').map(str::trim).collect::<Vec<_>>();
  if parts.len() <= 1 {
    return trimmed.to_string();
  }

  let tail = parts.last().copied().unwrap_or_default().to_ascii_lowercase();
  let is_quality_suffix = matches!(
    tail.as_str(),
    "low" | "medium" | "high" | "ultralow" | "ultra low" | "tiny"
  );

  if is_quality_suffix {
    parts[..parts.len() - 1].join(", ")
  } else {
    trimmed.to_string()
  }
}

fn is_generic_track_label(label: &str) -> bool {
  let normalized = normalize_track_label(label);
  normalized.is_empty()
    || matches!(
      normalized.as_str(),
      "tiny"
        | "audioonly"
        | "default"
        | "audio"
        | "medium"
        | "low"
        | "high"
        | "ultralow"
        | "ultrahigh"
    )
}

fn resolve_default_audio_language(info: &Value) -> Option<String> {
  let formats = info.get("formats")?.as_array()?;
  let mut best: Option<(i32, i64, u32, String)> = None;

  for format in formats {
    let acodec = format.get("acodec").and_then(Value::as_str).unwrap_or_default();
    if acodec == "none" {
      continue;
    }
    let language = format.get("language").and_then(Value::as_str)?.trim();
    if language.is_empty() {
      continue;
    }

    let vcodec = format.get("vcodec").and_then(Value::as_str).unwrap_or_default();
    let audio_only_score = if vcodec == "none" { 1 } else { 0 };
    let language_preference = format
      .get("language_preference")
      .and_then(parse_i64_value)
      .unwrap_or(0);
    let abr = format.get("abr").and_then(parse_kbps_value).unwrap_or(0);
    let current = (
      audio_only_score,
      language_preference,
      abr,
      normalize_language_code(language),
    );

    if let Some(existing) = &best {
      if current > *existing {
        best = Some(current);
      }
    } else {
      best = Some(current);
    }
  }

  best.map(|item| item.3)
}

async fn resolve_effective_multi_audio_languages(
  yt_dlp_path: &str,
  url: &str,
  requested_languages: &[String],
  cookies: &str,
  proxy_url: &str,
) -> (Option<String>, Vec<String>) {
  let all_existing = requested_languages
    .iter()
    .any(|item| item.trim().eq_ignore_ascii_case("all_existing"));
  let mut requested = Vec::new();
  for item in requested_languages {
    let code = normalize_language_code(item);
    if code.is_empty() || code == "default" || code == "all_existing" || requested.contains(&code) {
      continue;
    }
    requested.push(code);
  }
  if requested.is_empty() && !all_existing {
    return (None, Vec::new());
  }

  let mut cmd = Command::new(yt_dlp_path);
  hide_windows_console(&mut cmd);
  cmd.arg("--dump-single-json")
    .arg("--no-warnings")
    .arg("--no-playlist")
    .arg(url)
    .stdout(Stdio::piped())
    .stderr(Stdio::null());
  append_cookies(&mut cmd, cookies, None);
  append_proxy_arg(&mut cmd, proxy_url);

  let output = match cmd.output().await {
    Ok(out) if out.status.success() => out,
    _ => return (None, Vec::new()),
  };

  let info: Value = match serde_json::from_slice(&output.stdout) {
    Ok(v) => v,
    Err(_) => return (None, Vec::new()),
  };

  let available = parse_available_audio_languages(&info);
  if available.is_empty() {
    return (None, Vec::new());
  }
  let default_language = resolve_default_audio_language(&info);

  if all_existing {
    let mut all_available = Vec::new();
    let mut all_available_normalized = Vec::new();
    for language in available {
      let normalized = normalize_language_code(&language);
      if normalized.is_empty() {
        continue;
      }
      if all_available_normalized.contains(&normalized) {
        continue;
      }
      all_available_normalized.push(normalized);
      all_available.push(language.trim().to_string());
    }
    return (None, all_available);
  }

  let mut effective = Vec::new();
  let mut effective_normalized = Vec::new();
  for wanted in requested {
    if let Some(found) = available
      .iter()
      .find(|got| language_matches(&wanted, &normalize_language_code(got)))
    {
      let picked = found.trim().to_string();
      let picked_normalized = normalize_language_code(&picked);
      if let Some(default_lang) = default_language.as_deref() {
        if language_matches(default_lang, &picked_normalized) {
          continue;
        }
      }
      if effective_normalized.contains(&picked_normalized) {
        continue;
      }
      if !effective.contains(&picked) {
        effective_normalized.push(picked_normalized);
        effective.push(picked);
      }
    }
  }

  (default_language, effective)
}

async fn resolve_all_existing_audio_tracks(
  yt_dlp_path: &str,
  url: &str,
  cookies: &str,
  proxy_url: &str,
) -> Vec<ResolvedAudioTrack> {
  let mut cmd = Command::new(yt_dlp_path);
  hide_windows_console(&mut cmd);
  cmd.arg("--dump-single-json")
    .arg("--no-warnings")
    .arg("--no-playlist")
    .arg(url)
    .stdout(Stdio::piped())
    .stderr(Stdio::null());
  append_cookies(&mut cmd, cookies, None);
  append_proxy_arg(&mut cmd, proxy_url);

  let output = match cmd.output().await {
    Ok(out) if out.status.success() => out,
    _ => return Vec::new(),
  };

  let info: Value = match serde_json::from_slice(&output.stdout) {
    Ok(v) => v,
    Err(_) => return Vec::new(),
  };

  let Some(formats) = info.get("formats").and_then(Value::as_array) else {
    return Vec::new();
  };

  let mut best_by_track: std::collections::HashMap<String, (i32, i64, u32, ResolvedAudioTrack)> =
    std::collections::HashMap::new();

  for format in formats {
    let acodec = format.get("acodec").and_then(Value::as_str).unwrap_or_default();
    if acodec == "none" {
      continue;
    }
    let Some(format_id) = format.get("format_id").and_then(Value::as_str) else {
      continue;
    };
    let format_id = format_id.trim();
    if format_id.is_empty() {
      continue;
    }

    let language_raw = format.get("language").and_then(Value::as_str).unwrap_or("").trim();
    let language_preference = format
      .get("language_preference")
      .and_then(parse_i64_value)
      .unwrap_or(0);
    let language_key = if language_raw.is_empty() {
      if language_preference > 0 {
        "default".to_string()
      } else {
        continue;
      }
    } else {
      normalize_language_code(language_raw)
    };
    if language_key.is_empty() {
      continue;
    }

    let track_label = format
      .get("format_note")
      .and_then(Value::as_str)
      .unwrap_or("")
      .trim()
      .to_string();
    let normalized_track_label = trim_quality_suffix(&track_label);
    let track_key = if normalized_track_label.is_empty() || is_generic_track_label(&normalized_track_label) {
      language_key.clone()
    } else {
      format!("{}|{}", language_key, normalize_track_label(&normalized_track_label))
    };

    let display_name = if !normalized_track_label.is_empty() && !is_generic_track_label(&normalized_track_label) {
      normalized_track_label.clone()
    } else if language_key == "default" {
      "Default".to_string()
    } else {
      language_display_name(language_raw).to_string()
    };

    let vcodec = format.get("vcodec").and_then(Value::as_str).unwrap_or_default();
    let audio_only_score = if vcodec == "none" { 1 } else { 0 };
    let abr = format.get("abr").and_then(parse_kbps_value).unwrap_or(0);
    let score = (audio_only_score, language_preference, abr);
    let candidate = ResolvedAudioTrack {
      format_id: format_id.to_string(),
      language: language_key.clone(),
      display_name,
    };

    match best_by_track.get(&track_key) {
      Some((prev_audio_only, prev_pref, prev_abr, _))
        if (*prev_audio_only, *prev_pref, *prev_abr) >= score => {}
      _ => {
        best_by_track.insert(track_key, (score.0, score.1, score.2, candidate));
      }
    }
  }

  let mut tracks: Vec<ResolvedAudioTrack> = best_by_track.into_values().map(|(_, _, _, t)| t).collect();
  tracks.sort_by(|a, b| {
    let left = format!("{}|{}", a.language, a.display_name);
    let right = format!("{}|{}", b.language, b.display_name);
    left.cmp(&right)
  });
  tracks
}
fn is_youtube_playlist_url(url: &str) -> bool {
  let lower = url.to_ascii_lowercase();
  lower.contains("youtube.com/playlist") && lower.contains("list=")
}

fn parse_format_line(line: &str) -> Option<FormatItem> {
  let trimmed = line.trim();
  if trimmed.is_empty() || trimmed.starts_with("ID") || trimmed.starts_with('-') || trimmed.starts_with('[')
  {
    return None;
  }

  let cols: Vec<&str> = trimmed.split_whitespace().collect();
  if cols.len() < 3 {
    return None;
  }

  let id = cols[0].to_string();
  if !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
    return None;
  }

  let ext = cols[1].to_string();
  let note = cols[2..].join(" ");

  Some(FormatItem { id, ext, note })
}

fn strip_ansi_sequences(line: &str) -> String {
  let mut out = String::with_capacity(line.len());
  let mut chars = line.chars().peekable();

  while let Some(ch) = chars.next() {
    if ch == '\u{1b}' {
      if matches!(chars.peek(), Some('[')) {
        let _ = chars.next();
        while let Some(next) = chars.next() {
          if ('@'..='~').contains(&next) {
            break;
          }
        }
      }
      continue;
    }
    if ch != '\r' {
      out.push(ch);
    }
  }

  out
}

fn parse_playlist_item_position(line: &str) -> Option<(u32, u32)> {
  let lower = line.to_ascii_lowercase();
  let marker = "downloading item ";
  let start = lower.find(marker)? + marker.len();
  let rest = &line[start..];

  let mut parts = rest.splitn(2, " of ");
  let item_idx = parts.next()?.trim().parse::<u32>().ok()?;
  let total = parts
    .next()?
    .split_whitespace()
    .next()?
    .trim_matches(|c: char| !c.is_ascii_digit())
    .parse::<u32>()
    .ok()?;

  if total == 0 {
    return None;
  }

  Some((item_idx, total))
}

fn sanitize_playlist_folder_name(raw: &str) -> String {
  let trimmed = raw.trim();
  if trimmed.is_empty() {
    return "playlist".to_string();
  }

  let sanitized = trimmed
    .chars()
    .map(|ch| {
      if ch.is_control() {
        return ' ';
      }
      if matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '\0') {
        return ' ';
      }
      if ch.is_alphanumeric() || matches!(ch, ' ' | '-' | '_') {
        ch
      } else {
        ' '
      }
    })
    .collect::<String>()
    .split_whitespace()
    .collect::<Vec<_>>()
    .join(" ")
    .trim_matches(['.', ' '])
    .to_string();

  if sanitized.is_empty() {
    return "playlist".to_string();
  }

  let upper = sanitized.to_ascii_uppercase();
  if matches!(
    upper.as_str(),
    "CON"
      | "PRN"
      | "AUX"
      | "NUL"
      | "COM1"
      | "COM2"
      | "COM3"
      | "COM4"
      | "COM5"
      | "COM6"
      | "COM7"
      | "COM8"
      | "COM9"
      | "LPT1"
      | "LPT2"
      | "LPT3"
      | "LPT4"
      | "LPT5"
      | "LPT6"
      | "LPT7"
      | "LPT8"
      | "LPT9"
  ) {
    return format!("{sanitized}_");
  }

  sanitized
}

async fn resolve_playlist_meta(
  yt_dlp_path: &str,
  url: &str,
  cookies: &str,
  proxy_url: &str,
) -> (Option<u32>, Option<String>) {
  let mut cmd = Command::new(yt_dlp_path);
  hide_windows_console(&mut cmd);
  cmd.arg("--flat-playlist")
    .arg("--dump-single-json")
    .arg("--no-warnings")
    .arg(url)
    .stdout(Stdio::piped())
    .stderr(Stdio::null());
  append_cookies(&mut cmd, cookies, None);
  append_proxy_arg(&mut cmd, proxy_url);

  let output = match cmd.output().await {
    Ok(out) => out,
    Err(_) => return (None, None),
  };
  if !output.status.success() {
    return (None, None);
  }

  let info: Value = match serde_json::from_slice(&output.stdout) {
    Ok(v) => v,
    Err(_) => return (None, None),
  };

  let total = info
    .get("entries")
    .and_then(Value::as_array)
    .map(|entries| entries.len() as u32)
    .filter(|count| *count > 0);

  let folder = info
    .get("title")
    .and_then(Value::as_str)
    .map(sanitize_playlist_folder_name)
    .filter(|name| !name.is_empty());

  (total, folder)
}

async fn resolve_single_video_title(
  yt_dlp_path: &str,
  url: &str,
  cookies: &str,
  proxy_url: &str,
) -> Option<String> {
  let mut cmd = Command::new(yt_dlp_path);
  hide_windows_console(&mut cmd);
  cmd.arg("--dump-single-json")
    .arg("--no-playlist")
    .arg("--no-warnings")
    .arg(url)
    .stdout(Stdio::piped())
    .stderr(Stdio::null());
  append_cookies(&mut cmd, cookies, None);
  append_proxy_arg(&mut cmd, proxy_url);

  let output = cmd.output().await.ok()?;
  if !output.status.success() {
    return None;
  }

  let info: Value = serde_json::from_slice(&output.stdout).ok()?;
  info
    .get("title")
    .and_then(Value::as_str)
    .map(str::trim)
    .filter(|title| !title.is_empty())
    .map(|title| title.to_string())
}

fn parse_output_file_from_line(line: &str) -> Option<String> {
  let prefixes = [
    "[download] Destination: ",
    "[ExtractAudio] Destination: ",
    "[Merger] Merging formats into \"",
    "__YT_OUTFILE__",
  ];

  for prefix in prefixes {
    if let Some(rest) = line.strip_prefix(prefix) {
      if prefix.ends_with('\"') {
        let cleaned = rest.trim().trim_matches('"').to_string();
        if !cleaned.is_empty() && is_plausible_output_path(&cleaned) {
          return Some(cleaned);
        }
      } else {
        let cleaned = rest.trim().trim_matches('"').to_string();
        if !cleaned.is_empty() && is_plausible_output_path(&cleaned) {
          return Some(cleaned);
        }
      }
    }
  }

  if let Some(rest) = line.strip_prefix("[download] ") {
    if let Some(path) = rest.strip_suffix(" has already been downloaded") {
      let cleaned = path.trim().trim_matches('"').to_string();
      if !cleaned.is_empty() {
        return Some(cleaned);
      }
    }
  }

  if let Some(rest) = line.strip_prefix("[VideoRemuxer] Remuxing video from ") {
    if let Some((_, dst)) = rest.split_once(" to ") {
      let cleaned = dst.trim().trim_matches('"').to_string();
      if !cleaned.is_empty() {
        return Some(cleaned);
      }
    }
  }

  None
}

fn is_plausible_output_path(path: &str) -> bool {
  let trimmed = path.trim();
  if trimmed.is_empty() {
    return false;
  }
  if trimmed.eq_ignore_ascii_case("na") || trimmed.eq_ignore_ascii_case("none") {
    return false;
  }
  // Avoid treating plain tokens as file paths (e.g. "NA" from older yt-dlp templates).
  if !trimmed.contains('/') && !trimmed.contains('\\') {
    return false;
  }
  true
}

fn parse_subtitle_sidecar_file_from_line(line: &str) -> Option<String> {
  let prefixes = [
    "[info] Writing video subtitles to: ",
    "[info] Writing video subtitle ",
    "[info] Writing audio subtitles to: ",
  ];

  for prefix in prefixes {
    if let Some(rest) = line.strip_prefix(prefix) {
      let candidate = if prefix == "[info] Writing video subtitle " {
        // Pattern example: [info] Writing video subtitle en to: /path/file.en.vtt
        if let Some((_, path)) = rest.split_once(" to: ") {
          path
        } else {
          continue;
        }
      } else {
        rest
      };

      let cleaned = candidate.trim().trim_matches('"').to_string();
      if !cleaned.is_empty() {
        return Some(cleaned);
      }
    }
  }

  None
}

fn parse_title_line(line: &str) -> Option<String> {
  let title = line
    .strip_prefix("__YT_TITLE__")
    .map(str::trim)
    .filter(|s| !s.is_empty())
    .map(ToString::to_string)?;

  // yt-dlp may occasionally emit extractor-level placeholders (e.g. "Youtube").
  // Do not let those overwrite an already meaningful title in the UI.
  if matches!(title.to_ascii_lowercase().as_str(), "youtube" | "youtube video") {
    return None;
  }

  Some(title)
}

fn extract_youtube_video_id(url: &str) -> Option<String> {
  let trimmed = url.trim();
  if trimmed.is_empty() {
    return None;
  }

  if let Some(pos) = trimmed.find("youtu.be/") {
    let rest = &trimmed[(pos + "youtu.be/".len())..];
    let id = rest
      .split(['?', '&', '#', '/'])
      .next()
      .unwrap_or("")
      .trim();
    if !id.is_empty() {
      return Some(id.to_string());
    }
  }

  if let Some(pos) = trimmed.find("v=") {
    let rest = &trimmed[(pos + 2)..];
    let id = rest
      .split(['&', '#', '/', '?'])
      .next()
      .unwrap_or("")
      .trim();
    if !id.is_empty() {
      return Some(id.to_string());
    }
  }

  None
}

fn push_delete_hint(hints: &mut Vec<String>, value: &str) {
  let trimmed = value.trim();
  if trimmed.is_empty() {
    return;
  }
  let lowered = trimmed.to_ascii_lowercase();
  if !hints.contains(&lowered) {
    hints.push(lowered);
  }
}

fn try_remove_file(path: &Path) -> std::io::Result<()> {
  match std::fs::remove_file(path) {
    Ok(_) => Ok(()),
    Err(first_err) => {
      #[cfg(target_os = "windows")]
      {
        if let Ok(metadata) = std::fs::metadata(path) {
          let mut perms = metadata.permissions();
          if perms.readonly() {
            perms.set_readonly(false);
            let _ = std::fs::set_permissions(path, perms);
          }
        }
      }
      match std::fs::remove_file(path) {
        Ok(_) => Ok(()),
        Err(_) => Err(first_err),
      }
    }
  }
}

fn normalize_cookie_header(raw: &str) -> Option<String> {
  let normalized = raw.replace("\r\n", "\n").replace('\r', "\n");
  let trimmed = normalized.trim();
  if trimmed.is_empty() {
    return None;
  }

  if trimmed.to_ascii_lowercase().starts_with("cookie:") {
    let value = trimmed[7..].trim();
    return if value.is_empty() {
      None
    } else {
      Some(value.to_string())
    };
  }

  let mut pairs = Vec::new();
  let mut has_netscape_rows = false;

  for line in normalized.lines() {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
      continue;
    }
    let cols: Vec<&str> = line.split('\t').collect();
    if cols.len() >= 7 {
      has_netscape_rows = true;
      let name = cols[5].trim();
      let value = cols[6].trim();
      if name.eq_ignore_ascii_case("name") && value.eq_ignore_ascii_case("value") {
        continue;
      }
      if !name.is_empty() {
        pairs.push(format!("{name}={value}"));
      }
    }
  }

  if has_netscape_rows {
    return if pairs.is_empty() {
      None
    } else {
      Some(pairs.join("; "))
    };
  }

  let merged = normalized
    .lines()
    .map(str::trim)
    .filter(|line| !line.is_empty())
    .collect::<Vec<_>>()
    .join("; ");

  if merged.is_empty() {
    return None;
  }

  if merged.to_ascii_lowercase().starts_with("cookie:") {
    let value = merged[7..].trim();
    return if value.is_empty() {
      None
    } else {
      Some(value.to_string())
    };
  }

  Some(merged)
}

fn maybe_write_cookie_file(cookies: &str, preferred_dir: Option<&Path>) -> Option<PathBuf> {
  let normalized = cookies.replace("\r\n", "\n").replace('\r', "\n");
  let mut cookie_lines = Vec::new();

  for line in normalized.lines() {
    let trimmed = line.trim();
    if trimmed.is_empty() {
      continue;
    }
    let cols: Vec<&str> = trimmed.split('\t').collect();
    if cols.len() < 7 {
      return None;
    }
    cookie_lines.push(trimmed.to_string());
  }

  if cookie_lines.is_empty() {
    return None;
  }

  let base_dir = preferred_dir
    .map(PathBuf::from)
    .unwrap_or_else(std::env::temp_dir);
  if std::fs::create_dir_all(&base_dir).is_err() {
    return None;
  }

  let cookie_path = base_dir.join(format!("yt-dlp-cookies-{}.txt", now_unix_ms()));
  let mut content = String::from("# Netscape HTTP Cookie File\n");
  content.push_str(&cookie_lines.join("\n"));
  content.push('\n');

  if std::fs::write(&cookie_path, content).is_err() {
    return None;
  }

  Some(cookie_path)
}

fn append_cookies(cmd: &mut Command, cookies: &str, preferred_dir: Option<&Path>) {
  if let Some(cookie_file) = maybe_write_cookie_file(cookies, preferred_dir) {
    cmd.arg("--cookies").arg(cookie_file);
    return;
  }

  if let Some(header_value) = normalize_cookie_header(cookies) {
    cmd.arg("--add-header")
      .arg(format!("Cookie:{header_value}"));
  }
}

fn build_all_existing_audio_selector(tracks: &[ResolvedAudioTrack]) -> Option<String> {
  let mut ids = Vec::new();
  for track in tracks {
    let format_id = track.format_id.trim();
    if format_id.is_empty() || ids.iter().any(|existing| existing == format_id) {
      continue;
    }
    ids.push(format_id.to_string());
  }

  if ids.len() <= 1 {
    None
  } else {
    Some(ids.join("+"))
  }
}

fn append_proxy_arg(cmd: &mut Command, proxy_url: &str) {
  let proxy_url = proxy_url.trim();
  if proxy_url.is_empty() {
    return;
  }
  cmd.arg("--proxy").arg(proxy_url);
}

fn hide_windows_console(_cmd: &mut Command) {
  #[cfg(target_os = "windows")]
  {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    _cmd.as_std_mut().creation_flags(CREATE_NO_WINDOW);
  }
}

async fn forward_lines<R: AsyncRead + Unpin + Send + 'static>(reader: R, tx: mpsc::UnboundedSender<String>) {
  let mut reader = BufReader::new(reader);
  let mut chunk = [0u8; 4096];
  let mut pending: Vec<u8> = Vec::new();

  loop {
    let read = match reader.read(&mut chunk).await {
      Ok(size) => size,
      Err(_) => break,
    };

    if read == 0 {
      if !pending.is_empty() {
        let line = String::from_utf8_lossy(&pending).to_string();
        let _ = tx.send(line);
      }
      break;
    }

    for &byte in &chunk[..read] {
      if byte == b'\n' || byte == b'\r' {
        if !pending.is_empty() {
          let line = String::from_utf8_lossy(&pending).to_string();
          let _ = tx.send(line);
          pending.clear();
        }
        continue;
      }
      pending.push(byte);
    }
  }
}

async fn append_task_log_line(task_id: &str, line: &str) {
  let mut logs = TASK_LOG_LINES.write().await;
  let lines = logs.entry(task_id.to_string()).or_insert_with(Vec::new);
  lines.push(line.to_string());
  if lines.len() > MAX_LOG_LINES_PER_TASK {
    let overflow = lines.len() - MAX_LOG_LINES_PER_TASK;
    lines.drain(0..overflow);
  }
}

fn is_subtitle_sidecar_path(path: &Path) -> bool {
  matches!(
    path.extension().and_then(|v| v.to_str()),
    Some(ext)
      if ["vtt", "srt", "ass", "ssa", "lrc", "srv1", "srv2", "srv3", "ttml", "json3"]
        .iter()
        .any(|allowed| ext.eq_ignore_ascii_case(allowed))
  )
}

async fn register_task_file_path(task_id: &str, file_path: &str) {
  if !is_plausible_output_path(file_path) {
    return;
  }
  let mut manifest = TASK_FILE_MANIFEST.write().await;
  let entry = manifest.entry(task_id.to_string()).or_insert_with(Vec::new);
  if !entry.iter().any(|existing| existing == file_path) {
    entry.push(file_path.to_string());
  }
}

async fn get_task_manifest_files(task_id: &str) -> Vec<PathBuf> {
  let files = TASK_FILE_MANIFEST
    .read()
    .await
    .get(task_id)
    .cloned()
    .unwrap_or_default();
  let mut out: Vec<PathBuf> = files
    .into_iter()
    .filter(|path| is_plausible_output_path(path))
    .map(PathBuf::from)
    .collect();
  out.sort();
  out.dedup();
  out
}

async fn cleanup_embedded_subtitle_sidecars(task_id: &str) {
  let manifest_files = get_task_manifest_files(task_id).await;
  let output_files = TASK_OUTPUT_FILES
    .read()
    .await
    .get(task_id)
    .cloned()
    .unwrap_or_default();
  let mut subtitle_files = Vec::new();
  for file in &manifest_files {
    if is_subtitle_sidecar_path(file) {
      subtitle_files.push(file.clone());
      continue;
    }
    if let Some(path) = file.to_str() {
      subtitle_files.extend(cleanup::collect_related_subtitle_sidecar_files(path));
    }
  }
  for output_file in &output_files {
    subtitle_files.extend(cleanup::collect_related_subtitle_sidecar_files(output_file));
  }

  if subtitle_files.is_empty() {
    if let Some(lines) = TASK_LOG_LINES.read().await.get(task_id).cloned() {
      for line in lines {
        let clean = strip_ansi_sequences(&line);
        if let Some(file) = parse_output_file_from_line(clean.trim()) {
          register_task_file_path(task_id, &file).await;
          subtitle_files.extend(cleanup::collect_related_subtitle_sidecar_files(&file));
        }
        if let Some(file) = parse_subtitle_sidecar_file_from_line(clean.trim()) {
          register_task_file_path(task_id, &file).await;
          subtitle_files.push(PathBuf::from(file));
        }
      }
    }
  }
  subtitle_files.sort();
  subtitle_files.dedup();

  if subtitle_files.is_empty() {
    return;
  }

  let mut removed = 0usize;
  let mut pending = subtitle_files;
  for _ in 0..20 {
    let mut next_pending = Vec::new();
    for path in pending {
      if !path.exists() {
        continue;
      }
      match try_remove_file(&path) {
        Ok(_) => removed += 1,
        Err(_) => next_pending.push(path),
      }
    }
    if next_pending.is_empty() {
      pending = next_pending;
      break;
    }
    pending = next_pending;
    sleep(Duration::from_millis(150)).await;
  }

  for path in pending {
    if path.exists() {
      append_task_log_line(
        task_id,
        &format!("[app] cleanup subtitle sidecar failed: {}", path.display()),
      )
      .await;
    }
  }

  if removed > 0 {
    append_task_log_line(
      task_id,
      &format!("[app] cleaned {} subtitle sidecar files", removed),
    )
    .await;
  }
}

async fn acquire_download_slot(
  app: &AppHandle,
  cancel_rx: &mut watch::Receiver<bool>,
) -> Result<DownloadSlotPermit, TaskExit> {
  loop {
    if *cancel_rx.borrow() {
      return Err(TaskExit::Canceled);
    }

    let limit = match settings::store::load_settings(app).await {
      Ok(s) => s.normalized().concurrent_downloads.clamp(1, 5) as usize,
      Err(_) => 2usize,
    };

    let active = ACTIVE_DOWNLOADS.load(Ordering::SeqCst);
    if active < limit
      && ACTIVE_DOWNLOADS
        .compare_exchange(active, active + 1, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok()
    {
      return Ok(DownloadSlotPermit);
    }

    tokio::select! {
      _ = DOWNLOAD_SLOT_NOTIFY.notified() => {}
      changed = cancel_rx.changed() => {
        if changed.is_ok() && *cancel_rx.borrow() {
          return Err(TaskExit::Canceled);
        }
      }
    }
  }
}

async fn execute_once(
  app: &AppHandle,
  task_id: &str,
  payload: &StartDownloadPayload,
  cancel_rx: &mut watch::Receiver<bool>,
) -> TaskExit {
  let subtitle_enabled = payload.mode != "audio" && payload.subtitle_enabled;
  let settings = match settings::store::load_settings(app).await {
    Ok(s) => s.normalized(),
    Err(e) => {
      append_task_log_line(task_id, &format!("[app] load settings failed: {e}")).await;
      return TaskExit::Failed(format!("load settings failed: {e}"));
    }
  };

  if settings.download_dir.trim().is_empty() {
    append_task_log_line(task_id, "[app] download directory is not configured").await;
    return TaskExit::Failed("download directory is not configured".to_string());
  }

  let binary_status = match binaries::ensure_ready(app) {
    Ok(s) => s,
    Err(e) => {
      append_task_log_line(task_id, &format!("[app] binaries ensure failed: {e}")).await;
      return TaskExit::Failed(e);
    }
  };

  let is_playlist_download = is_youtube_playlist_url(&payload.url);
  let (playlist_total_items, playlist_folder_name) = if is_playlist_download {
    resolve_playlist_meta(
      &binary_status.yt_dlp_path,
      &payload.url,
      &settings.cookies,
      &settings.proxy_url,
    )
    .await
  } else {
    (None, None)
  };
  if !is_playlist_download {
    if let Some(title) = resolve_single_video_title(
      &binary_status.yt_dlp_path,
      &payload.url,
      &settings.cookies,
      &settings.proxy_url,
    )
    .await
    {
      emit_task_meta(app, task_id, Some(title));
    }
  }
  let output_template = map_template_to_ytdlp(&settings.filename_template);
  let output_path = if is_playlist_download {
    let folder = playlist_folder_name.unwrap_or_else(|| "playlist".to_string());
    Path::new(&settings.download_dir).join(format!(
      "{folder}/{output_template}.%(ext)s"
    ))
  } else {
    Path::new(&settings.download_dir).join(format!("{output_template}.%(ext)s"))
  };

  let mut cmd = Command::new(&binary_status.yt_dlp_path);
  hide_windows_console(&mut cmd);
  let task_temp_dir = Path::new(&settings.download_dir)
    .join(".ytdui-temp")
    .join(task_id);
  if let Err(e) = std::fs::create_dir_all(&task_temp_dir) {
    append_task_log_line(
      task_id,
      &format!(
        "[app] create temp dir failed (fallback to default temp): {} ({e})",
        task_temp_dir.display()
      ),
    )
    .await;
  } else {
    TASK_TEMP_DIRS
      .write()
      .await
      .insert(task_id.to_string(), task_temp_dir.to_string_lossy().to_string());
  }

  cmd.arg("--newline")
    .arg("--progress")
    .arg("--progress-delta")
    .arg("1")
    .arg("--progress-template")
    .arg("download:__YT_PROGRESS__%(progress._percent_str)s|%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(progress.speed)s|%(progress.eta)s|%(progress.fragment_index)s|%(progress.fragment_count)s|%(progress._downloaded_bytes_str)s|%(progress._total_bytes_str)s|%(progress._total_bytes_estimate_str)s")
    .arg("--no-warnings")
    .arg("--print")
    .arg("before_dl:__YT_TITLE__%(title)s")
    .arg("--print")
    .arg("before_dl:__YT_OUTFILE__%(filepath)s")
    .arg("--print")
    .arg("after_move:__YT_OUTFILE__%(filepath)s")
    .arg("--ffmpeg-location")
    .arg(&binary_status.ffmpeg_path)
    .arg("--paths")
    .arg(format!("temp:{}", task_temp_dir.to_string_lossy()))
    .arg("-o")
    .arg(output_path.to_string_lossy().to_string());

  append_cookies(&mut cmd, &settings.cookies, Some(&task_temp_dir));
  append_proxy_arg(&mut cmd, &settings.proxy_url);

  if !is_playlist_download {
    cmd.arg("--no-playlist");
  }

  if payload.mode == "audio" {
    let source_audio_bitrate_kbps = if payload.export_mp3 {
      resolve_source_audio_bitrate_kbps(
        &binary_status.yt_dlp_path,
        &payload.url,
        payload.selected_audio_format_id.as_deref(),
        &settings.cookies,
        &settings.proxy_url,
      )
      .await
    } else {
      None
    };

    if let Some(audio_id) = payload.selected_audio_format_id.as_deref() {
      cmd.arg("-f").arg(audio_id);
    } else {
      cmd.arg("-f").arg(default_audio_only_format(payload.export_mp3));
    }

    // Attach cover art and media tags (artist/album/title/etc.) when available.
    // Missing fields are ignored by yt-dlp/ffmpeg without failing the task.
    cmd.arg("--add-metadata")
      .arg("--embed-thumbnail")
      .arg("--convert-thumbnails")
      .arg("jpg")
      .arg("--parse-metadata")
      .arg("%(artist,uploader)s:%(meta_artist)s");

    if payload.export_mp3 {
      cmd.arg("-x").arg("--audio-format").arg("mp3");
      if let Some(bitrate_kbps) = source_audio_bitrate_kbps {
        cmd.arg("--postprocessor-args")
          .arg(format!("ffmpeg:-b:a {bitrate_kbps}k"));
      }
    }
  } else {
    let selected_video = payload.selected_video_format_id.as_deref();
    let selected_audio = payload.selected_audio_format_id.as_deref();
    let all_existing_mode = settings
      .multi_audio_languages
      .iter()
      .any(|language| language.trim().eq_ignore_ascii_case("all_existing"));
    let mut default_audio_language_for_metadata: Option<String> = None;
    let mut effective_multi_audio_languages: Vec<String> = Vec::new();
    let mut all_existing_tracks: Vec<ResolvedAudioTrack> = Vec::new();
    let use_multi_audio_probe = selected_video.is_none()
      && selected_audio.is_none()
      && settings
        .multi_audio_languages
        .iter()
        .any(|language| language.trim().to_ascii_lowercase() != "default");
    let multi_audio_selector = if use_multi_audio_probe {
      if all_existing_mode {
        all_existing_tracks = resolve_all_existing_audio_tracks(
          &binary_status.yt_dlp_path,
          &payload.url,
          &settings.cookies,
          &settings.proxy_url,
        )
        .await;
        build_all_existing_audio_selector(&all_existing_tracks)
      } else {
        let (default_language, effective_languages) = resolve_effective_multi_audio_languages(
          &binary_status.yt_dlp_path,
          &payload.url,
          &settings.multi_audio_languages,
          &settings.cookies,
          &settings.proxy_url,
        )
        .await;
        default_audio_language_for_metadata = default_language;
        effective_multi_audio_languages = effective_languages;
        build_multi_audio_selector(&effective_multi_audio_languages, true)
      }
    } else {
      None
    };
    let use_lossless_container =
      cfg!(target_os = "windows") && (payload.subtitle_enabled || multi_audio_selector.is_some());

    let video_format = if selected_video.is_none() && selected_audio.is_none() {
      if let Some(selector) = multi_audio_selector.as_deref() {
        cmd.arg("--audio-multistreams");
        default_video_format_with_multi_audio(&settings.default_video_quality, selector)
      } else {
        default_video_format(&settings.default_video_quality, None)
      }
    } else {
      match (selected_video, selected_audio) {
        (Some(v), Some(a)) => format!("{v}+{a}"),
        (Some(v), None) => format!("{v}+ba/best"),
        (None, a) => default_video_format(&settings.default_video_quality, a),
      }
    };

    let mut postprocessor_args = String::new();
    if all_existing_mode && !all_existing_tracks.is_empty() {
      let mut args = Vec::new();
      for (index, track) in all_existing_tracks.iter().enumerate() {
        args.push(format!(
          "-metadata:s:a:{index} language={}",
          language_to_iso639_2(&track.language)
        ));
        args.push(format!(
          "-metadata:s:a:{index} title={}",
          track.display_name.replace(' ', "_")
        ));
      }
      if !args.is_empty() {
        postprocessor_args.push_str(&args.join(" "));
      }
    } else if let Some(audio_meta_args) = build_audio_metadata_postprocessor_args(
      default_audio_language_for_metadata.as_deref(),
      &effective_multi_audio_languages,
      &payload.ui_language,
    ) {
      postprocessor_args.push_str(&audio_meta_args);
    }

    cmd.arg("-f")
      .arg(&video_format)
      .arg("--merge-output-format")
      .arg(if use_lossless_container { "mkv" } else { "mp4" });
    append_task_log_line(task_id, &format!("[app] format selector: {video_format}")).await;
    if !postprocessor_args.trim().is_empty() {
      cmd.arg("--postprocessor-args")
        .arg(format!("ffmpeg:{postprocessor_args}"));
    }
  }

  if subtitle_enabled {
    cmd
      .arg("--write-subs")
      .arg("--embed-subs")
      .arg("--sub-format")
      .arg("srt/best")
      .arg("--convert-subs")
      .arg("srt")
      .arg("--sub-langs")
        .arg("all");
    if cfg!(target_os = "windows") {
      cmd.arg("--compat-options").arg("no-keep-subs");
    }
  }

  cmd.arg(&payload.url).stdout(Stdio::piped()).stderr(Stdio::piped());

  let mut child = match cmd.spawn() {
    Ok(c) => c,
    Err(e) => {
      append_task_log_line(task_id, &format!("[app] spawn yt-dlp failed: {e}")).await;
      return TaskExit::Failed(format!("spawn yt-dlp failed: {e}"));
    }
  };

  emit_status(app, task_id, "downloading", None);

  let stdout = match child.stdout.take() {
    Some(s) => s,
    None => {
      append_task_log_line(task_id, "[app] missing yt-dlp stdout").await;
      return TaskExit::Failed("missing yt-dlp stdout".to_string());
    }
  };

  let stderr = match child.stderr.take() {
    Some(s) => s,
    None => {
      append_task_log_line(task_id, "[app] missing yt-dlp stderr").await;
      return TaskExit::Failed("missing yt-dlp stderr".to_string());
    }
  };

  let (tx, mut rx) = mpsc::unbounded_channel::<String>();
  tokio::spawn(forward_lines(stdout, tx.clone()));
  tokio::spawn(forward_lines(stderr, tx.clone()));
  drop(tx);

  let mut last_error = String::new();
  let mut playlist_last_completed_count: Option<u32> = None;
  let mut playlist_total_announced: Option<u32> = None;
  let mut playlist_started_items: u32 = 0;
  let mut entered_post_processing = false;

  if let Some(total) = playlist_total_items {
    playlist_total_announced = Some(total);
    emit_status(app, task_id, "downloading", Some(format!("播放列表共 {total} 个视频")));
  }

  loop {
    tokio::select! {
      maybe_line = rx.recv() => {
        match maybe_line {
          Some(line) => {
            let line = strip_ansi_sequences(&line);
            let line = line.trim().to_string();
            if line.is_empty() {
              continue;
            }
            append_task_log_line(task_id, &line).await;

            if !entered_post_processing
              && (line.starts_with("[Merger]")
                || line.starts_with("[VideoRemuxer]")
                || line.starts_with("[EmbedSubtitle]")
                || line.starts_with("[ExtractAudio]")
                || line.contains("Merging formats into")
                || line.contains("Embedding subtitles"))
            {
              entered_post_processing = true;
              emit_status(app, task_id, "post_processing", None);
            }

            if let Some(title) = parse_title_line(&line) {
              emit_task_meta(app, task_id, Some(title));
              if is_playlist_download {
                playlist_started_items = playlist_started_items.saturating_add(1);
                if let Some(total) = playlist_total_items {
                  let completed = playlist_started_items.saturating_sub(1).min(total);
                  if playlist_last_completed_count != Some(completed) {
                    playlist_last_completed_count = Some(completed);
                    let percent = (completed as f32 * 100.0) / total as f32;
                    let progress = TaskProgressEvent {
                      task_id: task_id.to_string(),
                      percent,
                      speed: None,
                      eta: None,
                      playlist_completed: Some(completed),
                      playlist_total: Some(total),
                      raw: line.clone(),
                    };
                    let _ = app.emit("task-progress", progress);
                  }
                }
              }
            }

            if is_playlist_download {
              if let Some((item_idx, total)) = parse_playlist_item_position(&line) {
                if playlist_total_announced != Some(total) {
                  playlist_total_announced = Some(total);
                  emit_status(app, task_id, "downloading", Some(format!("播放列表共 {total} 个视频")));
                }

                playlist_started_items = playlist_started_items.max(item_idx);
                let completed = item_idx.saturating_sub(1).min(total);
                if playlist_last_completed_count != Some(completed) {
                  playlist_last_completed_count = Some(completed);
                  let percent = (completed as f32 * 100.0) / total as f32;
                  let progress = TaskProgressEvent {
                    task_id: task_id.to_string(),
                    percent,
                    speed: None,
                    eta: None,
                    playlist_completed: Some(completed),
                    playlist_total: Some(total),
                    raw: line.clone(),
                  };
                  let _ = app.emit("task-progress", progress);
                }
              }
            } else if let Some(progress) = progress_parser::parse_single_video_progress(task_id, &line) {
              let _ = app.emit("task-progress", progress);
            }

            if let Some(output_file) = parse_output_file_from_line(&line) {
              register_task_file_path(task_id, &output_file).await;
              let mut files = TASK_OUTPUT_FILES.write().await;
              let entry = files.entry(task_id.to_string()).or_insert_with(Vec::new);
              if !entry.contains(&output_file) {
                entry.push(output_file);
              }
            }
            if let Some(subtitle_file) = parse_subtitle_sidecar_file_from_line(&line) {
              register_task_file_path(task_id, &subtitle_file).await;
            }
            if line.contains("ERROR") || line.contains("Error") {
              last_error = line;
            }
          }
          None => break,
        }
      }
      changed = cancel_rx.changed() => {
        if changed.is_ok() && *cancel_rx.borrow() {
          let _ = child.kill().await;
          return TaskExit::Canceled;
        }
      }
    }
  }

  tokio::select! {
    res = child.wait() => {
      match res {
        Ok(status) if status.success() => TaskExit::Done,
        Ok(_) => {
          if last_error.is_empty() {
            TaskExit::Failed("download failed".to_string())
          } else {
            TaskExit::Failed(last_error)
          }
        }
        Err(e) => TaskExit::Failed(format!("wait child failed: {e}")),
      }
    }
    changed = cancel_rx.changed() => {
      if changed.is_ok() && *cancel_rx.borrow() {
        let _ = child.kill().await;
        TaskExit::Canceled
      } else {
        TaskExit::Failed("cancel channel closed unexpectedly".to_string())
      }
    }
  }
}

async fn run_download_task(
  app: AppHandle,
  task_id: String,
  payload: StartDownloadPayload,
  mut cancel_rx: watch::Receiver<bool>,
) {
  let max_auto_retries = 2u8;
  let subtitle_enabled = payload.mode != "audio" && payload.subtitle_enabled;

  for attempt in 0..=max_auto_retries {
    append_task_log_line(
      &task_id,
      &format!("[app] attempt {}/{}", attempt + 1, max_auto_retries + 1),
    )
    .await;

    let _permit = match acquire_download_slot(&app, &mut cancel_rx).await {
      Ok(p) => p,
      Err(TaskExit::Canceled) => {
        append_task_log_line(&task_id, "[app] canceled before acquiring slot").await;
        emit_status(&app, &task_id, "canceled", Some("任务已取消".to_string()));
        break;
      }
      Err(TaskExit::Failed(msg)) => {
        append_task_log_line(&task_id, &format!("[app] acquire slot failed: {msg}")).await;
        emit_status(&app, &task_id, "failed", Some(msg));
        break;
      }
      Err(TaskExit::Done) => unreachable!(),
    };

    emit_status(&app, &task_id, "fetching_meta", None);

    match execute_once(&app, &task_id, &payload, &mut cancel_rx).await {
      TaskExit::Done => {
        if subtitle_enabled {
          cleanup_embedded_subtitle_sidecars(&task_id).await;
        }
        emit_status(&app, &task_id, "done", None);
        break;
      }
      TaskExit::Canceled => {
        append_task_log_line(&task_id, "[app] task canceled").await;
        emit_status(&app, &task_id, "canceled", Some("任务已取消".to_string()));
        break;
      }
      TaskExit::Failed(msg) => {
        append_task_log_line(&task_id, &format!("[app] attempt failed: {msg}")).await;
        if attempt < max_auto_retries {
          emit_status(
            &app,
            &task_id,
            "queued",
            Some(format!("下载失败，自动重试 {}/{}: {}", attempt + 1, max_auto_retries, msg)),
          );
          continue;
        }

        append_task_log_line(&task_id, &format!("[app] final failure: {msg}")).await;
        emit_status(&app, &task_id, "failed", Some(msg));
        break;
      }
    }
  }

  TASK_CANCEL.write().await.remove(&task_id);
}

async fn schedule_download(app: &AppHandle, payload: StartDownloadPayload) -> String {
  let task_id = build_task_id();
  let (cancel_tx, cancel_rx) = watch::channel(false);

  TASK_CANCEL.write().await.insert(task_id.clone(), cancel_tx);
  TASK_PAYLOADS.write().await.insert(task_id.clone(), payload.clone());
  TASK_FILE_MANIFEST.write().await.insert(task_id.clone(), Vec::new());
  TASK_LOG_LINES.write().await.insert(task_id.clone(), Vec::new());
  update_runtime_status(&task_id, "queued", None, Some(payload.url.clone())).await;

  emit_status(app, &task_id, "queued", None);

  let app_clone = app.clone();
  let task_id_clone = task_id.clone();
  tokio::spawn(async move {
    run_download_task(app_clone, task_id_clone, payload, cancel_rx).await;
  });

  task_id
}

#[tauri::command]
pub async fn parse_urls(raw_text: String) -> Result<Vec<String>, String> {
  let mut out = Vec::new();
  for line in raw_text.lines() {
    let trimmed = line.trim();
    if trimmed.starts_with("http") {
      out.push(trimmed.to_string());
    }
  }
  out.sort();
  out.dedup();
  Ok(out)
}

#[tauri::command]
pub async fn fetch_formats(app: tauri::AppHandle, url: String) -> Result<Vec<FormatItem>, String> {
  let status = binaries::ensure_ready(&app)?;
  let settings = settings::store::load_settings(&app)
    .await
    .unwrap_or_default()
    .normalized();
  let mut cmd = Command::new(status.yt_dlp_path);
  hide_windows_console(&mut cmd);
  cmd.arg("-F")
    .arg("--no-warnings")
    .arg("--no-playlist")
    .arg(url)
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
  append_cookies(&mut cmd, &settings.cookies, None);
  append_proxy_arg(&mut cmd, &settings.proxy_url);

  let mut child = cmd.spawn().map_err(|e| format!("spawn yt-dlp failed: {e}"))?;

  let stdout = child.stdout.take().ok_or_else(|| "missing yt-dlp stdout".to_string())?;
  let mut reader = BufReader::new(stdout).lines();
  let mut formats = Vec::new();

  while let Some(line) = reader
    .next_line()
    .await
    .map_err(|e| format!("read yt-dlp output failed: {e}"))?
  {
    if let Some(item) = parse_format_line(&line) {
      formats.push(item);
    }
  }

  let output = child
    .wait_with_output()
    .await
    .map_err(|e| format!("wait yt-dlp failed: {e}"))?;

  if !output.status.success() {
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    return Err(format!("yt-dlp -F failed: {stderr}"));
  }

  if formats.is_empty() {
    return Err("no formats parsed from yt-dlp output".to_string());
  }

  Ok(formats)
}

#[tauri::command]
pub async fn start_download(app: tauri::AppHandle, payload: StartDownloadPayload) -> Result<String, String> {
  Ok(schedule_download(&app, payload).await)
}

#[tauri::command]
pub async fn enqueue_tasks(app: tauri::AppHandle, payload: EnqueuePayload) -> Result<Vec<String>, String> {
  let mut task_ids = Vec::new();
  for url in payload.urls {
    let trimmed = url.trim();
    if !trimmed.starts_with("http") {
      continue;
    }

    let id = schedule_download(
      &app,
      StartDownloadPayload {
        url: trimmed.to_string(),
        mode: payload.mode.clone(),
        ui_language: payload.ui_language.clone(),
        export_mp3: payload.export_mp3,
        subtitle_enabled: payload.subtitle_enabled,
        selected_video_format_id: payload.selected_video_format_id.clone(),
        selected_audio_format_id: payload.selected_audio_format_id.clone(),
      },
    )
    .await;
    task_ids.push(id);
  }

  if task_ids.is_empty() {
    return Err("no valid urls to enqueue".to_string());
  }

  Ok(task_ids)
}

#[tauri::command]
pub async fn cancel_task(task_id: String) -> Result<(), String> {
  let sender = TASK_CANCEL
    .read()
    .await
    .get(&task_id)
    .cloned()
    .ok_or_else(|| format!("task not running: {task_id}"))?;

  sender
    .send(true)
    .map_err(|e| format!("cancel signal failed: {e}"))
}

#[tauri::command]
pub async fn open_download_dir(app: tauri::AppHandle) -> Result<(), String> {
  let settings = settings::store::load_settings(&app).await?.normalized();
  let dir = settings.download_dir.trim();
  if dir.is_empty() {
    return Err("download directory is not configured".to_string());
  }

  #[cfg(target_os = "macos")]
  let mut cmd = Command::new("open");
  #[cfg(target_os = "linux")]
  let mut cmd = Command::new("xdg-open");
  #[cfg(target_os = "windows")]
  let mut cmd = Command::new("explorer");

  cmd.arg(dir)
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .map_err(|e| format!("open download dir failed: {e}"))?;

  Ok(())
}

#[tauri::command]
pub async fn delete_task(
  app: tauri::AppHandle,
  task_id: String,
  delete_file: bool,
  url_hint: Option<String>,
  title_hint: Option<String>,
) -> Result<(), String> {
  let mut requested_cancel = false;
  if let Some(sender) = TASK_CANCEL.read().await.get(&task_id).cloned() {
    requested_cancel = true;
    let _ = sender.send(true);
  }

  if requested_cancel {
    for _ in 0..100 {
      if !TASK_CANCEL.read().await.contains_key(&task_id) {
        break;
      }
      sleep(Duration::from_millis(100)).await;
    }
  }

  if delete_file {
    let payload = TASK_PAYLOADS.read().await.get(&task_id).cloned();
    let runtime = TASK_RUNTIME.read().await.get(&task_id).cloned();
    let mut manifest_files = get_task_manifest_files(&task_id).await;
    let mut output_files = TASK_OUTPUT_FILES
      .read()
      .await
      .get(&task_id)
      .cloned()
      .unwrap_or_default();
    output_files.retain(|p| is_plausible_output_path(p));
    let mut subtitle_files_from_log: Vec<PathBuf> = Vec::new();
    let mut hinted_incomplete_files: Vec<PathBuf> = Vec::new();
    let mut hinted_media_files: Vec<PathBuf> = Vec::new();

    let log_lines = TASK_LOG_LINES.read().await.get(&task_id).cloned().unwrap_or_default();
    if output_files.is_empty() {
      for line in &log_lines {
        let clean = strip_ansi_sequences(line);
        if let Some(file) = parse_output_file_from_line(clean.trim()) {
          register_task_file_path(&task_id, &file).await;
          manifest_files.push(PathBuf::from(file.clone()));
          output_files.push(file);
        }
      }
    }
    for line in &log_lines {
      let clean = strip_ansi_sequences(line);
      if let Some(file) = parse_subtitle_sidecar_file_from_line(clean.trim()) {
        register_task_file_path(&task_id, &file).await;
        manifest_files.push(PathBuf::from(file.clone()));
        subtitle_files_from_log.push(PathBuf::from(file));
      }
    }

    if let Ok(s) = settings::store::load_settings(&app).await {
      let settings = s.normalized();
      if !settings.download_dir.trim().is_empty() {
        let mut hints = Vec::new();
        if let Some(payload) = &payload {
          if let Some(video_id) = extract_youtube_video_id(&payload.url) {
            push_delete_hint(&mut hints, &video_id);
          }
        }
        if let Some(runtime) = &runtime {
          if let Some(video_id) = extract_youtube_video_id(&runtime.url) {
            push_delete_hint(&mut hints, &video_id);
          }
        }
        if let Some(url) = url_hint.as_deref() {
          if let Some(video_id) = extract_youtube_video_id(url) {
            push_delete_hint(&mut hints, &video_id);
          }
        }
        if let Some(title) = title_hint.as_deref() {
          push_delete_hint(&mut hints, title);
        }
        for line in &log_lines {
          if let Some(title) = parse_title_line(line) {
            push_delete_hint(&mut hints, &title);
          }
        }
        hinted_incomplete_files = cleanup::collect_incomplete_files_by_hints(&settings.download_dir, &hints);
        hinted_media_files = cleanup::collect_media_files_by_hints(&settings.download_dir, &hints);
      }
    }

    output_files.sort();
    output_files.dedup();
    subtitle_files_from_log.sort();
    subtitle_files_from_log.dedup();
    hinted_media_files.sort();
    hinted_media_files.dedup();
    hinted_incomplete_files.sort();
    hinted_incomplete_files.dedup();
    let mut files_to_delete: Vec<PathBuf> = Vec::new();
    files_to_delete.extend(manifest_files.iter().cloned());
    for file in &manifest_files {
      if let Some(path) = file.to_str() {
        files_to_delete.extend(cleanup::collect_related_temp_files(path));
        files_to_delete.extend(cleanup::collect_related_subtitle_sidecar_files(path));
      }
    }
    for file in &output_files {
      files_to_delete.extend(cleanup::collect_related_temp_files(file));
      files_to_delete.extend(cleanup::collect_related_subtitle_sidecar_files(file));
    }
    files_to_delete.extend(subtitle_files_from_log.iter().cloned());
    if files_to_delete.is_empty() {
      files_to_delete.extend(hinted_media_files.iter().cloned());
      files_to_delete.extend(hinted_incomplete_files.iter().cloned());
      for related in hinted_media_files
        .iter()
        .filter_map(|path| path.to_str())
      {
        files_to_delete.extend(cleanup::collect_related_temp_files(related));
        files_to_delete.extend(cleanup::collect_related_subtitle_sidecar_files(related));
      }
    }
    files_to_delete.sort();
    files_to_delete.dedup();

    for _ in 0..60 {
      let mut pending = 0usize;
      for related in &files_to_delete {
        if related.exists() {
          if try_remove_file(related).is_err() && related.exists() {
            append_task_log_line(
              &task_id,
              &format!("[app] delete file failed: {}", related.display()),
            )
            .await;
            pending += 1;
          }
        }
      }
      if pending == 0 {
        break;
      }
      sleep(Duration::from_millis(150)).await;
    }

    let leftovers: Vec<String> = files_to_delete
      .iter()
      .filter(|p| p.exists())
      .map(|p| p.display().to_string())
      .collect();
    if !leftovers.is_empty() {
      return Err(format!(
        "delete task files failed, leftover files: {}",
        leftovers.join(", ")
      ));
    }

    if let Some(temp_dir) = TASK_TEMP_DIRS.read().await.get(&task_id).cloned() {
      let temp_path = PathBuf::from(&temp_dir);
      if temp_path.exists() {
        if let Err(e) = std::fs::remove_dir_all(&temp_path) {
          if temp_path.exists() {
            return Err(format!(
              "delete task temp dir failed: {} ({e})",
              temp_path.display()
            ));
          }
        }
      }
    }
  }

  TASK_CANCEL.write().await.remove(&task_id);
  TASK_PAYLOADS.write().await.remove(&task_id);
  TASK_RUNTIME.write().await.remove(&task_id);
  TASK_OUTPUT_FILES.write().await.remove(&task_id);
  TASK_FILE_MANIFEST.write().await.remove(&task_id);
  TASK_LOG_LINES.write().await.remove(&task_id);
  TASK_TEMP_DIRS.write().await.remove(&task_id);
  Ok(())
}

#[tauri::command]
pub async fn get_task_log(task_id: String) -> Result<String, String> {
  let maybe_lines = {
    let logs = TASK_LOG_LINES.read().await;
    logs.get(&task_id).cloned()
  };

  if let Some(lines) = maybe_lines {
    if !lines.is_empty() {
      return Ok(lines.join("\n"));
    }
  }

  let runtime = TASK_RUNTIME.read().await;
  if let Some(info) = runtime.get(&task_id) {
    let mut fallback = vec![
      format!("[app] taskId: {}", info.task_id),
      format!("[app] status: {}", info.status),
    ];
    if !info.url.is_empty() {
      fallback.push(format!("[app] url: {}", info.url));
    }
    if let Some(msg) = &info.message {
      fallback.push(format!("[app] message: {msg}"));
    }
    return Ok(fallback.join("\n"));
  }

  Err(format!("task not found: {task_id}"))
}

#[tauri::command]
pub async fn retry_task(app: tauri::AppHandle, task_id: String) -> Result<String, String> {
  let payload = TASK_PAYLOADS
    .read()
    .await
    .get(&task_id)
    .cloned()
    .ok_or_else(|| format!("task not found: {task_id}"))?;

  Ok(schedule_download(&app, payload).await)
}

#[cfg(test)]
mod tests {
  use super::{
    build_all_existing_audio_selector, default_video_format_with_multi_audio, ResolvedAudioTrack,
  };

  #[test]
  fn all_existing_selector_uses_raw_format_ids() {
    let selector = build_all_existing_audio_selector(&[
      ResolvedAudioTrack {
        format_id: "139".to_string(),
        language: "default".to_string(),
        display_name: "Default".to_string(),
      },
      ResolvedAudioTrack {
        format_id: "251".to_string(),
        language: "en".to_string(),
        display_name: "English".to_string(),
      },
    ]);

    assert_eq!(selector.as_deref(), Some("139+251"));
  }

  #[test]
  fn multi_audio_format_does_not_fallback_to_single_stream_best() {
    let format = default_video_format_with_multi_audio("best", "139+251");
    assert_eq!(format, "bv*+139+251");
    assert!(!format.contains("/b/best"));
  }
}
