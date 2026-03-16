use crate::commands::tasks::TaskProgressEvent;

fn parse_progress_line(task_id: &str, line: &str) -> Option<TaskProgressEvent> {
  if !line.contains("[download]") || !line.contains('%') {
    return None;
  }

  let before_percent = line.split('%').next()?;
  let percent_token = before_percent
    .split_whitespace()
    .last()?
    .trim()
    .replace('%', "");
  let percent = percent_token.parse::<f32>().ok()?.clamp(0.0, 100.0);

  let speed = if let Some(idx) = line.find(" at ") {
    let part = &line[idx + 4..];
    Some(part.split_whitespace().next().unwrap_or_default().to_string())
  } else {
    None
  };

  let eta = if let Some(idx) = line.find("ETA ") {
    Some(line[idx + 4..].trim().to_string())
  } else {
    None
  };

  Some(TaskProgressEvent {
    task_id: task_id.to_string(),
    percent,
    speed,
    eta,
    playlist_completed: None,
    playlist_total: None,
    raw: line.to_string(),
  })
}

fn parse_fragment_position(line: &str) -> Option<(u32, u32)> {
  let lower = line.to_ascii_lowercase();
  let marker = "frag ";
  let start = lower.find(marker)? + marker.len();
  let rest = &lower[start..];

  let mut current = String::new();
  let mut total = String::new();
  let mut parsing_total = false;

  for ch in rest.chars() {
    if ch.is_ascii_digit() {
      if parsing_total {
        total.push(ch);
      } else {
        current.push(ch);
      }
      continue;
    }

    if ch == '/' && !parsing_total {
      parsing_total = true;
      continue;
    }

    if parsing_total && !total.is_empty() {
      break;
    }
    if !parsing_total && !current.is_empty() {
      break;
    }
  }

  let current = current.parse::<u32>().ok()?;
  let total = total.parse::<u32>().ok()?;
  if total == 0 {
    return None;
  }
  Some((current.min(total), total))
}

fn parse_u64_text(value: &str) -> Option<u64> {
  let trimmed = value.trim();
  if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("na") || trimmed.eq_ignore_ascii_case("none") {
    return None;
  }
  trimmed
    .parse::<u64>()
    .ok()
    .or_else(|| trimmed.parse::<f64>().ok().map(|v| v.max(0.0).round() as u64))
}

fn parse_bytes_with_unit(text: &str) -> Option<u64> {
  let mut normalized = text.trim().to_string();
  if normalized.is_empty() {
    return None;
  }

  normalized = normalized
    .replace("/s", "")
    .replace("iB", "ib")
    .replace("IB", "ib")
    .replace("B", "b");
  let lower = normalized.to_ascii_lowercase();

  let units = [
    ("kib", 1024f64),
    ("mib", 1024f64 * 1024f64),
    ("gib", 1024f64 * 1024f64 * 1024f64),
    ("tib", 1024f64 * 1024f64 * 1024f64 * 1024f64),
    ("kb", 1000f64),
    ("mb", 1000f64 * 1000f64),
    ("gb", 1000f64 * 1000f64 * 1000f64),
    ("tb", 1000f64 * 1000f64 * 1000f64 * 1000f64),
    ("b", 1f64),
  ];

  for (unit, factor) in units {
    if let Some(num) = lower.strip_suffix(unit) {
      let value = num.trim().parse::<f64>().ok()?;
      return Some((value * factor).max(0.0).round() as u64);
    }
  }

  lower.parse::<f64>().ok().map(|v| v.max(0.0).round() as u64)
}

fn parse_bytes_field(primary: &str, readable: Option<&str>) -> Option<u64> {
  parse_u64_text(primary).or_else(|| readable.and_then(parse_bytes_with_unit))
}

fn parse_progress_template_line(task_id: &str, line: &str) -> Option<TaskProgressEvent> {
  let marker = "__YT_PROGRESS__";
  let idx = line.find(marker)?;
  let content = &line[idx + marker.len()..];
  let fields = content.split('|').collect::<Vec<_>>();
  if fields.len() < 11 {
    return None;
  }

  let percent_text = fields[0].trim().trim_end_matches('%').trim();
  let mut percent = percent_text.parse::<f32>().ok();

  let downloaded_bytes = parse_bytes_field(fields[1], Some(fields[8]));
  let total_bytes = parse_bytes_field(fields[2], Some(fields[9]))
    .or_else(|| parse_bytes_field(fields[3], Some(fields[10])));

  if percent.is_none() {
    if let (Some(downloaded), Some(total)) = (downloaded_bytes, total_bytes) {
      if total > 0 {
        percent = Some((downloaded as f32 * 100.0) / total as f32);
      }
    }
  }

  if percent.is_none() {
    let speed_bytes = parse_bytes_with_unit(fields[4]);
    let eta_seconds = parse_u64_text(fields[5]);
    if let (Some(downloaded), Some(speed), Some(eta)) = (downloaded_bytes, speed_bytes, eta_seconds) {
      if speed > 0 {
        let estimated_total = downloaded.saturating_add(speed.saturating_mul(eta));
        if estimated_total > 0 {
          percent = Some((downloaded as f32 * 100.0) / estimated_total as f32);
        }
      }
    }
  }

  if percent.is_none() {
    let frag_index = fields[6].trim().parse::<u32>().ok();
    let frag_count = fields[7].trim().parse::<u32>().ok();
    if let (Some(index), Some(count)) = (frag_index, frag_count) {
      if count > 0 {
        percent = Some((index.min(count) as f32 * 100.0) / count as f32);
      }
    }
  }

  let percent = percent?.clamp(0.0, 100.0);

  let speed = {
    let raw = fields[4].trim();
    if raw.is_empty() || raw.eq_ignore_ascii_case("NA") || raw.eq_ignore_ascii_case("None") {
      None
    } else {
      Some(raw.to_string())
    }
  };
  let eta = {
    let raw = fields[5].trim();
    if raw.is_empty() || raw.eq_ignore_ascii_case("NA") || raw.eq_ignore_ascii_case("None") {
      None
    } else {
      Some(raw.to_string())
    }
  };

  Some(TaskProgressEvent {
    task_id: task_id.to_string(),
    percent,
    speed,
    eta,
    playlist_completed: None,
    playlist_total: None,
    raw: line.to_string(),
  })
}

pub(super) fn parse_single_video_progress(task_id: &str, line: &str) -> Option<TaskProgressEvent> {
  if let Some(progress) = parse_progress_template_line(task_id, line) {
    return Some(progress);
  }

  let progress_from_percent = parse_progress_line(task_id, line);
  let fragment = parse_fragment_position(line);

  match (progress_from_percent, fragment) {
    (Some(mut progress), Some((current, total))) => {
      let frag_percent = (current as f32 * 100.0) / total as f32;
      if frag_percent > progress.percent {
        progress.percent = frag_percent.clamp(0.0, 100.0);
      }
      Some(progress)
    }
    (Some(progress), None) => Some(progress),
    (None, Some((current, total))) => Some(TaskProgressEvent {
      task_id: task_id.to_string(),
      percent: (current as f32 * 100.0 / total as f32).clamp(0.0, 100.0),
      speed: None,
      eta: None,
      playlist_completed: None,
      playlist_total: None,
      raw: line.to_string(),
    }),
    (None, None) => None,
  }
}

#[cfg(test)]
mod tests {
  use super::parse_single_video_progress;

  #[test]
  fn parses_progress_template_line() {
    let line = "__YT_PROGRESS__18.2%|1024|8192|NA|1.0MiB/s|30|NA|NA|1.0KiB|8.0KiB|NA";
    let progress = parse_single_video_progress("task-1", line).expect("should parse");
    assert!((progress.percent - 18.2).abs() < 0.01);
    assert_eq!(progress.speed.as_deref(), Some("1.0MiB/s"));
    assert_eq!(progress.eta.as_deref(), Some("30"));
  }

  #[test]
  fn falls_back_to_fragment_progress() {
    let line = "[download] fragment info: frag 3/10";
    let progress = parse_single_video_progress("task-2", line).expect("should parse");
    assert!((progress.percent - 30.0).abs() < 0.01);
    assert!(progress.speed.is_none());
    assert!(progress.eta.is_none());
  }
}
