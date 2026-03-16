use std::path::PathBuf;

pub(super) fn collect_related_temp_files(output_file: &str) -> Vec<PathBuf> {
  let path = PathBuf::from(output_file);
  let mut files = vec![path.clone()];

  let part = PathBuf::from(format!("{output_file}.part"));
  let ytdl = PathBuf::from(format!("{output_file}.ytdl"));
  files.push(part);
  files.push(ytdl);

  if let (Some(parent), Some(name)) = (path.parent(), path.file_name().and_then(|v| v.to_str())) {
    if let Ok(entries) = std::fs::read_dir(parent) {
      let part_prefix = format!("{name}.part");
      let ytdl_name = format!("{name}.ytdl");
      let stem_prefix = path
        .file_stem()
        .and_then(|v| v.to_str())
        .map(|stem| format!("{stem}."))
        .unwrap_or_default();
      for entry in entries.flatten() {
        let entry_path = entry.path();
        if !entry_path.is_file() {
          continue;
        }
        if let Some(entry_name) = entry_path.file_name().and_then(|v| v.to_str()) {
          let is_direct_temp = entry_name == ytdl_name || entry_name.starts_with(&part_prefix);
          let is_stem_related_temp = !stem_prefix.is_empty()
            && entry_name.starts_with(&stem_prefix)
            && (entry_name.contains(".part") || entry_name.ends_with(".ytdl"));
          if is_direct_temp || is_stem_related_temp {
            files.push(entry_path);
          }
        }
      }
    }
  }

  files.sort();
  files.dedup();
  files
}

pub(super) fn collect_related_subtitle_sidecar_files(output_file: &str) -> Vec<PathBuf> {
  const SUBTITLE_EXTS: &[&str] = &[
    "vtt", "srt", "ass", "ssa", "lrc", "srv1", "srv2", "srv3", "ttml", "json3",
  ];

  let path = PathBuf::from(output_file);
  let Some(parent) = path.parent() else {
    return Vec::new();
  };
  let Some(stem) = path.file_stem().and_then(|v| v.to_str()) else {
    return Vec::new();
  };
  let stem_prefix = format!("{stem}.");
  let full_name_prefix = path
    .file_name()
    .and_then(|v| v.to_str())
    .map(|name| format!("{name}."))
    .unwrap_or_default();

  let mut out = Vec::new();
  if let Ok(entries) = std::fs::read_dir(parent) {
    for entry in entries.flatten() {
      let entry_path = entry.path();
      if !entry_path.is_file() {
        continue;
      }
      let Some(name) = entry_path.file_name().and_then(|v| v.to_str()) else {
        continue;
      };
      if !name.starts_with(&stem_prefix) && (full_name_prefix.is_empty() || !name.starts_with(&full_name_prefix)) {
        continue;
      }
      let Some(ext) = entry_path.extension().and_then(|v| v.to_str()) else {
        continue;
      };
      if SUBTITLE_EXTS.iter().any(|allowed| ext.eq_ignore_ascii_case(allowed)) {
        out.push(entry_path);
      }
    }
  }

  out.sort();
  out.dedup();
  out
}

pub(super) fn collect_incomplete_files_by_hints(download_dir: &str, hints: &[String]) -> Vec<PathBuf> {
  let root = PathBuf::from(download_dir);
  if !root.is_dir() {
    return Vec::new();
  }

  let lowered_hints: Vec<String> = hints
    .iter()
    .map(|v| v.trim().to_ascii_lowercase())
    .filter(|v| !v.is_empty())
    .collect();
  if lowered_hints.is_empty() {
    return Vec::new();
  }

  let mut dirs = vec![root];
  let mut out = Vec::new();
  while let Some(dir) = dirs.pop() {
    let entries = match std::fs::read_dir(&dir) {
      Ok(v) => v,
      Err(_) => continue,
    };
    for entry in entries.flatten() {
      let p = entry.path();
      if p.is_dir() {
        dirs.push(p);
        continue;
      }
      if !p.is_file() {
        continue;
      }
      let Some(name) = p.file_name().and_then(|v| v.to_str()) else {
        continue;
      };
      let lower_name = name.to_ascii_lowercase();
      let is_incomplete =
        lower_name.ends_with(".part") || lower_name.ends_with(".ytdl") || lower_name.contains(".part-");
      if !is_incomplete {
        continue;
      }
      if lowered_hints.iter().any(|hint| lower_name.contains(hint)) {
        out.push(p);
      }
    }
  }

  out.sort();
  out.dedup();
  out
}

fn normalize_match_text(input: &str) -> String {
  input
    .chars()
    .flat_map(|c| c.to_lowercase())
    .filter(|c| c.is_ascii_alphanumeric())
    .collect()
}

pub(super) fn collect_media_files_by_hints(download_dir: &str, hints: &[String]) -> Vec<PathBuf> {
  const MEDIA_EXTS: &[&str] = &[
    "mp4", "mkv", "webm", "mov", "m4v", "avi", "flv", "ts", "m4a", "mp3", "aac", "opus",
    "flac", "wav", "ogg", "oga",
  ];

  let root = PathBuf::from(download_dir);
  if !root.is_dir() {
    return Vec::new();
  }

  let lowered_hints: Vec<String> = hints
    .iter()
    .map(|v| v.trim().to_ascii_lowercase())
    .filter(|v| !v.is_empty())
    .collect();
  let normalized_hints: Vec<String> = hints
    .iter()
    .map(|v| normalize_match_text(v))
    .filter(|v| v.len() >= 4)
    .collect();
  if lowered_hints.is_empty() && normalized_hints.is_empty() {
    return Vec::new();
  }

  let mut dirs = vec![root];
  let mut out = Vec::new();
  while let Some(dir) = dirs.pop() {
    let entries = match std::fs::read_dir(&dir) {
      Ok(v) => v,
      Err(_) => continue,
    };
    for entry in entries.flatten() {
      let p = entry.path();
      if p.is_dir() {
        dirs.push(p);
        continue;
      }
      if !p.is_file() {
        continue;
      }
      let Some(ext) = p.extension().and_then(|v| v.to_str()) else {
        continue;
      };
      if !MEDIA_EXTS.iter().any(|allowed| ext.eq_ignore_ascii_case(allowed)) {
        continue;
      }
      let Some(name) = p.file_name().and_then(|v| v.to_str()) else {
        continue;
      };
      let lower_name = name.to_ascii_lowercase();
      let normalized_name = normalize_match_text(name);
      let lower_hit = lowered_hints.iter().any(|hint| lower_name.contains(hint));
      let normalized_hit = normalized_hints
        .iter()
        .any(|hint| normalized_name.contains(hint));
      if lower_hit || normalized_hit {
        out.push(p);
      }
    }
  }

  out.sort();
  out.dedup();
  out
}

#[cfg(test)]
mod tests {
  use super::{
    collect_incomplete_files_by_hints, collect_media_files_by_hints, collect_related_subtitle_sidecar_files,
    collect_related_temp_files,
  };
  use std::fs;
  use std::path::PathBuf;
  use std::time::{SystemTime, UNIX_EPOCH};

  fn make_temp_dir(name: &str) -> PathBuf {
    let now = SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .unwrap_or_default()
      .as_millis();
    let dir = std::env::temp_dir().join(format!("ytdui-test-{name}-{now}"));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
  }

  #[test]
  fn collects_related_temp_files() {
    let dir = make_temp_dir("temp-files");
    let output = dir.join("video.mp4");
    let part = dir.join("video.mp4.part");
    let ytdl = dir.join("video.mp4.ytdl");
    let segmented = dir.join("video.f137.mp4.part");
    fs::write(&output, b"x").expect("write output");
    fs::write(&part, b"x").expect("write part");
    fs::write(&ytdl, b"x").expect("write ytdl");
    fs::write(&segmented, b"x").expect("write segmented");

    let files = collect_related_temp_files(output.to_string_lossy().as_ref());
    let normalized: Vec<String> = files.iter().map(|p| p.to_string_lossy().to_string()).collect();
    assert!(normalized.iter().any(|p| p.ends_with("video.mp4.part")));
    assert!(normalized.iter().any(|p| p.ends_with("video.mp4.ytdl")));
    assert!(normalized.iter().any(|p| p.ends_with("video.f137.mp4.part")));

    let _ = fs::remove_dir_all(&dir);
  }

  #[test]
  fn collects_related_subtitle_sidecars() {
    let dir = make_temp_dir("subs");
    let output = dir.join("movie.mp4");
    let sub = dir.join("movie.en.vtt");
    let sub2 = dir.join("movie.zh-Hans.srt");
    let unrelated = dir.join("movie.jpg");
    fs::write(&output, b"x").expect("write output");
    fs::write(&sub, b"x").expect("write sub");
    fs::write(&sub2, b"x").expect("write sub2");
    fs::write(&unrelated, b"x").expect("write unrelated");

    let files = collect_related_subtitle_sidecar_files(output.to_string_lossy().as_ref());
    let normalized: Vec<String> = files.iter().map(|p| p.to_string_lossy().to_string()).collect();
    assert!(normalized.iter().any(|p| p.ends_with("movie.en.vtt")));
    assert!(normalized.iter().any(|p| p.ends_with("movie.zh-Hans.srt")));
    assert!(!normalized.iter().any(|p| p.ends_with("movie.jpg")));

    let _ = fs::remove_dir_all(&dir);
  }

  #[test]
  fn collects_incomplete_files_by_hints() {
    let dir = make_temp_dir("hints");
    let match_file = dir.join("abc123-video.mp4.part");
    let no_match_file = dir.join("zzz-video.mp4.part");
    fs::write(&match_file, b"x").expect("write match");
    fs::write(&no_match_file, b"x").expect("write no match");

    let files = collect_incomplete_files_by_hints(
      dir.to_string_lossy().as_ref(),
      &[String::from("abc123"), String::from("other")],
    );
    let normalized: Vec<String> = files.iter().map(|p| p.to_string_lossy().to_string()).collect();
    assert!(normalized.iter().any(|p| p.ends_with("abc123-video.mp4.part")));
    assert!(!normalized.iter().any(|p| p.ends_with("zzz-video.mp4.part")));

    let _ = fs::remove_dir_all(&dir);
  }

  #[test]
  fn collects_media_files_by_hints() {
    let dir = make_temp_dir("media-hints");
    let match_by_id = dir.join("My_Video_abc123.mp4");
    let match_by_title = dir.join("Summer_Trip_Final.m4a");
    let no_match = dir.join("random_song.mp3");
    fs::write(&match_by_id, b"x").expect("write match by id");
    fs::write(&match_by_title, b"x").expect("write match by title");
    fs::write(&no_match, b"x").expect("write no match");

    let files = collect_media_files_by_hints(
      dir.to_string_lossy().as_ref(),
      &[String::from("abc123"), String::from("summer trip")],
    );
    let normalized: Vec<String> = files.iter().map(|p| p.to_string_lossy().to_string()).collect();
    assert!(normalized.iter().any(|p| p.ends_with("My_Video_abc123.mp4")));
    assert!(normalized.iter().any(|p| p.ends_with("Summer_Trip_Final.m4a")));
    assert!(!normalized.iter().any(|p| p.ends_with("random_song.mp3")));

    let _ = fs::remove_dir_all(&dir);
  }
}
