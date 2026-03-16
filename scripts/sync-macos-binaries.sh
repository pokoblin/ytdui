#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
TARGET_DIR="$ROOT_DIR/src-tauri/bin/macos-aarch64"

mkdir -p "$TARGET_DIR"

YTDLP_SRC="${YTDLP_BINARY:-$(command -v yt-dlp || true)}"
FFMPEG_SRC="${FFMPEG_BINARY:-$(command -v ffmpeg || true)}"

if [ -z "$YTDLP_SRC" ] || [ ! -f "$YTDLP_SRC" ]; then
  echo "yt-dlp source binary not found. Set YTDLP_BINARY=/absolute/path/to/yt-dlp"
  exit 1
fi

if [ -z "$FFMPEG_SRC" ] || [ ! -f "$FFMPEG_SRC" ]; then
  echo "ffmpeg source binary not found. Set FFMPEG_BINARY=/absolute/path/to/ffmpeg"
  exit 1
fi

# We require standalone Mach-O binaries for packaging on macOS.
if ! file "$YTDLP_SRC" | grep -q "Mach-O"; then
  echo "Refusing to copy yt-dlp: not a standalone Mach-O binary ($YTDLP_SRC)"
  echo "Tip: download official macOS yt-dlp binary and pass YTDLP_BINARY=/path/to/yt-dlp"
  exit 1
fi

if ! file "$FFMPEG_SRC" | grep -q "Mach-O"; then
  echo "Refusing to copy ffmpeg: not a standalone Mach-O binary ($FFMPEG_SRC)"
  exit 1
fi

cp "$YTDLP_SRC" "$TARGET_DIR/yt-dlp"
cp "$FFMPEG_SRC" "$TARGET_DIR/ffmpeg"
chmod +x "$TARGET_DIR/yt-dlp" "$TARGET_DIR/ffmpeg"

echo "Synced binaries to: $TARGET_DIR"
ls -lh "$TARGET_DIR/yt-dlp" "$TARGET_DIR/ffmpeg"
