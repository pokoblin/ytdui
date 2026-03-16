# ytdui

[English](https://github.com/pokoblin/ytdui/blob/main/README.md) | [简体中文](https://github.com/pokoblin/ytdui/blob/main/README_ZH_CN.md) | [繁體中文](https://github.com/pokoblin/ytdui/blob/main/README_ZH_TW.md) | 日本語 | [한국어](https://github.com/pokoblin/ytdui/blob/main/README_KO.md) | [Español](https://github.com/pokoblin/ytdui/blob/main/README_ES.md)

このソフトは AI 駆動の Vibe Coding 方式で開発され、次のオープンソースプロジェクトを基盤として構築されています。

- [Rust](https://rust-lang.org/)
- [Tauri](https://github.com/tauri-apps/tauri)
- [yt-dlp](https://github.com/yt-dlp/yt-dlp)
- [ffmpeg](https://github.com/FFmpeg/FFmpeg)

## 主な機能

- 動画と音声のダウンロードに対応。
- 複数 URL の一括入力と YouTube プレイリストのダウンロードに対応（1 回の送信につき 1 つのプレイリスト）。
- 並列ダウンロードで効率を向上。
- 既定の動画品質を設定可能（Best / 8K / 4K / 1080p / 720p）。
- 字幕のダウンロードとソフト字幕の埋め込みに対応。
- 複数音声トラックのダウンロードと埋め込みに対応。
- 情報が利用可能な場合、音声ファイルにメタデータを自動埋め込み（カバー画像、タイトル、アーティスト、アルバム）。
- 音声モードでは MP3 への自動変換に対応し、可能な場合は元音声のビットレートに追従。
- MP3 変換を無効にした場合は、高品質な M4A を優先し、存在しない場合は他の最良音声形式をダウンロード。
- プレイリストのダウンロード時に専用サブフォルダを自動作成。
- 命名テンプレートとトークンのカスタマイズに対応。
- ログインが必要なケースや bot 判定対策向けに Cookies の入力に対応。
- プロキシ設定に対応（HTTP / HTTPS / SOCKS5 / SOCKS5H）。
- 調査用に失敗タスクのログをコピー可能。
- 外観モードに対応（Auto / Light / Dark）。
- 多言語 UI に対応。
- macOS と Windows に対応。

## スクリーンショット

<p align="center">
  <img src="screenshots/01.png" alt="screenshot 01" width="49%" />
  <img src="screenshots/02.png" alt="screenshot 02" width="49%" />
</p>

## ダウンロード

> [!IMPORTANT]
> macOS で初めて `ytdui.app` を Applications フォルダへ移動した後は、通常どおり起動するために隔離属性を削除する必要があります:
> `xattr -rd com.apple.quarantine /Applications/ytdui.app`

### 👉 [最新バージョンをダウンロード](https://github.com/pokoblin/ytdui/releases/latest)

## 法的免責事項

### 1. 一般情報

**ytdui**（以下「本ソフトウェア」）は、`yt-dlp` や `ffmpeg` のような技術ツールをより便利に利用するためのオープンソース GUI です。本ソフトウェアは現状有姿で提供され、いかなる種類の保証もありません。

### 2. 利用目的

本ソフトウェアは**個人利用、教育用途、アーカイブ用途のみ**を目的としています。開発者は、著作権で保護されたコンテンツの無断ダウンロード、配布、商用利用を推奨・容認・支援しません。

### 3. 利用規約および法令遵守

本ソフトウェアを使用することで、以下を遵守する責任が利用者本人にあることを理解し、同意したものとみなされます。

- YouTube（Google LLC）の利用規約
- 利用者の居住地域に適用される著作権関連法規
- サードパーティコンテンツに関するライセンス条件

### 4. DRM の回避を行わないこと

本ソフトウェアは技術的なラッパーとして機能するものであり、いかなる DRM（デジタル著作権管理）や技術的保護手段も**回避、復号、無効化しません**。基盤となるオープンソースライブラリ（`yt-dlp`）から技術的にアクセス可能なコンテンツのダウンロードのみを補助します。

### 5. 非公式プロジェクトであること

**ytdui** は独立したプロジェクトであり、YouTube、Google LLC、その子会社とは一切関係がなく、承認・保守・支援・推奨も受けていません。すべての商標、サービスマーク、名称は各権利者に帰属します。

### 6. 責任の制限

いかなる場合も、開発者は本ソフトウェアの使用または使用不能によって生じた直接的、間接的、付随的、結果的損害、または利用者の行為に起因する法的問題について責任を負いません。

## License

MIT License
