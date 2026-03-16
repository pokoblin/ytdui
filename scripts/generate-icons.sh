#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DEFAULT_INPUT="$ROOT_DIR/src-tauri/icons/icon-master.svg"
DEFAULT_OUTPUT="$ROOT_DIR/src-tauri/icons"

INPUT_PATH="${1:-$DEFAULT_INPUT}"
OUTPUT_DIR="${2:-$DEFAULT_OUTPUT}"

if [[ "$INPUT_PATH" != /* ]]; then
  INPUT_PATH="$ROOT_DIR/$INPUT_PATH"
fi

if [[ "$OUTPUT_DIR" != /* ]]; then
  OUTPUT_DIR="$ROOT_DIR/$OUTPUT_DIR"
fi

if [[ ! -f "$INPUT_PATH" ]]; then
  echo "错误: 未找到母版图标文件: $INPUT_PATH" >&2
  exit 1
fi

mkdir -p "$OUTPUT_DIR"

echo "正在生成图标..."
echo "输入:  $INPUT_PATH"
echo "输出:  $OUTPUT_DIR"

cd "$ROOT_DIR"
pnpm tauri icon "$INPUT_PATH" -o "$OUTPUT_DIR"

echo "完成: 图标已生成到 $OUTPUT_DIR"
