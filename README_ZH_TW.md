# ytdui

[English](https://github.com/pokoblin/ytdui/blob/main/README.md) | [简体中文](https://github.com/pokoblin/ytdui/blob/main/README_ZH_CN.md) | 繁體中文 | [日本語](https://github.com/pokoblin/ytdui/blob/main/README_JA.md) | [한국어](https://github.com/pokoblin/ytdui/blob/main/README_KO.md) | [Español](https://github.com/pokoblin/ytdui/blob/main/README_ES.md)

此軟體使用 AI 驅動的 Vibe Coding 方式開發，並基於以下開源專案實現：

- [Rust](https://rust-lang.org/)
- [Tauri](https://github.com/tauri-apps/tauri)
- [yt-dlp](https://github.com/yt-dlp/yt-dlp)
- [ffmpeg](https://github.com/FFmpeg/FFmpeg)

## 功能特性

- 支援下載影片與音訊。
- 支援批次 URL 輸入與 YouTube 播放清單下載（每次提交僅支援 1 個播放清單）。
- 支援並行下載以提升效率。
- 可設定預設影片畫質（Best / 8K / 4K / 1080p / 720p）。
- 支援下載字幕並封裝軟字幕。
- 支援下載並封裝多音軌音訊。
- 在資訊可用時，自動為音訊檔寫入媒體中繼資料（封面、標題、歌手、專輯）。
- 音訊模式可選擇自動轉換為 MP3，並在可能情況下跟隨來源音訊碼率。
- 若未啟用 MP3 轉換，預設下載最佳品質 M4A；若無 M4A，則下載其他最佳可用音訊格式。
- 下載播放清單時會自動建立子資料夾存放對應檔案。
- 支援可自訂命名模板與變數拼接。
- 支援 Cookies 輸入，用於需要登入或反機器人驗證情境。
- 支援代理設定（HTTP / HTTPS / SOCKS5 / SOCKS5H）。
- 支援複製失敗任務日誌，方便排查問題。
- 支援外觀模式（Auto / Light / Dark）。
- 支援多語言介面。
- 支援 macOS 與 Windows。

## 截圖

<p align="center">
  <img src="screenshots/01.png" alt="screenshot 01" width="49%" />
  <img src="screenshots/02.png" alt="screenshot 02" width="49%" />
</p>

## 下載

> [!IMPORTANT]
> 在 macOS 首次將 ytdui.app 拖入 Applications 資料夾後，需先移除隔離屬性，才能正常開啟與使用：
> `xattr -rd com.apple.quarantine /Applications/ytdui.app`

### 👉 [下載最新版本](https://github.com/pokoblin/ytdui/releases/latest)

## 法律免責聲明

### 1. 一般說明

**ytdui**（以下稱「本軟體」）是開源圖形介面（GUI）工具，用於便捷使用 `yt-dlp` 與 `ffmpeg` 等技術元件。本軟體按「現況」提供，不附帶任何形式的明示或默示保證。

### 2. 使用目的

本軟體僅供**個人、教育與封存**用途。開發者不鼓勵、支持或認可任何未經授權之受著作權保護內容的下載、散布或商業使用行為。

### 3. 服務條款與法律合規

使用本軟體即表示你知悉並同意：遵守以下規範是你的個人責任：

- YouTube（Google LLC）的服務條款；
- 你所在地司法轄區的著作權法律法規；
- 任何第三方內容之授權條款。

### 4. 不規避數位版權保護（DRM）

本軟體僅作為技術封裝層，**不會**繞過、解密或規避任何數位版權管理（DRM）或技術保護措施。其僅對底層開源函式庫（`yt-dlp`）可存取的內容提供下載能力。

### 5. 無關聯聲明

**ytdui** 為獨立專案，與 YouTube、Google LLC 或其任何子公司無任何關聯，亦未獲其授權、維護、贊助或背書。所有商標、服務標誌與商品名稱均屬其各自所有者。

### 6. 責任限制

在任何情況下，開發者均不對因使用或無法使用本軟體所產生的任何直接、間接、附帶或衍生性損害負責，亦不對使用者行為引發的法律問題承擔責任。

## License

MIT License
