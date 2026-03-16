# ytdui

English | [简体中文](https://github.com/pokoblin/ytdui/blob/main/README_ZH_CN.md) | [繁體中文](https://github.com/pokoblin/ytdui/blob/main/README_ZH_TW.md) | [日本語](https://github.com/pokoblin/ytdui/blob/main/README_JA.md) | [한국어](https://github.com/pokoblin/ytdui/blob/main/README_KO.md) | [Español](https://github.com/pokoblin/ytdui/blob/main/README_ES.md)

This software is developed using an AI-driven Vibe Coding approach and is built upon the following open-source projects:

- [Rust](https://rust-lang.org/)
- [Tauri](https://github.com/tauri-apps/tauri)
- [yt-dlp](https://github.com/yt-dlp/yt-dlp)
- [ffmpeg](https://github.com/FFmpeg/FFmpeg)

## Features

- Supports video and audio downloads.
- Supports batch URL input and YouTube playlist downloads (one playlist per submission).
- Multi-threaded downloads for improved performance.
- Configurable default video quality (Best / 8K / 4K / 1080p / 720p).
- Supports subtitle download and soft subtitle embedding.
- Supports multi-audio track download and embedding.
- Automatically embeds audio metadata when available (cover art, title, artist, album).
- Optional MP3 conversion in audio mode, following the source bitrate when possible.
- If MP3 conversion is disabled, downloads the best-quality M4A or the best available audio format.
- Automatically creates a subfolder for playlist items.
- Customizable filename templates with token support.
- Supports cookies input for login-required or anti-bot scenarios.
- Supports proxy configuration (HTTP / HTTPS / SOCKS5 / SOCKS5H).
- Copyable failed-task logs for troubleshooting.
- Supports appearance modes (Auto / Light / Dark).
- Supports multiple languages.
- Supports macOS and Windows.

## Screenshots

<p align="center">
  <img src="screenshots/01.png" alt="screenshot 01" width="49%" />
  <img src="screenshots/02.png" alt="screenshot 02" width="49%" />
</p>

## Download

> [!IMPORTANT]
> When ytdui.app is dragged into the Applications folder for the first time on macOS, the quarantine attribute must be removed before it can be opened and used normally:
> `xattr -rd com.apple.quarantine /Applications/ytdui.app`

### 👉 [Download the latest version](https://github.com/pokoblin/ytdui/releases/latest)

## Legal Disclaimer

### 1. General Information

**ytdui** (hereinafter referred to as "the Software") is an open-source graphical user interface (GUI) designed for the convenience of using technical tools like `yt-dlp` and `ffmpeg`. The Software is provided "as is" without any warranty of any kind.

### 2. Purpose of Use

The Software is intended for **personal, educational, and archival purposes only**. The developer does not encourage, condone, or support any unauthorized downloading, distribution, or commercial use of copyrighted content.

### 3. Compliance with Terms of Service

By using the Software, you acknowledge that it is your sole responsibility to comply with:

- YouTube's (Google LLC) Terms of Service.
- The copyright laws and regulations of your local jurisdiction.
- The licensing terms of any third-party content.

### 4. No Circumvention of Digital Rights Management (DRM)

The Software acts as a technical wrapper and **does not** bypass, decrypt, or circumvent any Digital Rights Management (DRM) or technical protection measures. It only facilitates the downloading of content that is technically accessible through the underlying open-source libraries (`yt-dlp`).

### 5. No Affiliation

**ytdui** is an independent project. It is NOT affiliated with, authorized, maintained, sponsored, or endorsed by YouTube, Google LLC, or any of its subsidiaries. All trademarks, service marks, and trade names are the property of their respective owners.

### 6. Limitation of Liability

Under no circumstances shall the developer be liable for any direct, indirect, incidental, or consequential damages arising from the use or inability to use the Software, or any legal issues arising from the user's activities.

## License

MIT License
