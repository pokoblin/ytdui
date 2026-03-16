# ytdui

[English](https://github.com/pokoblin/ytdui/blob/main/README.md) | 简体中文 | [繁體中文](https://github.com/pokoblin/ytdui/blob/main/README_ZH_TW.md) | [日本語](https://github.com/pokoblin/ytdui/blob/main/README_JA.md) | [한국어](https://github.com/pokoblin/ytdui/blob/main/README_KO.md) | [Español](https://github.com/pokoblin/ytdui/blob/main/README_ES.md)

此软件使用 AI 驱动的 Vibe Coding 方式开发，并基于以下开源项目实现：

- [Rust](https://rust-lang.org/)
- [Tauri](https://github.com/tauri-apps/tauri)
- [yt-dlp](https://github.com/yt-dlp/yt-dlp)
- [ffmpeg](https://github.com/FFmpeg/FFmpeg)

## 功能特性

- 支持下载视频和音频。
- 支持批量 URL 输入与 YouTube 播放列表下载（每次提交仅支持 1 个播放列表）。
- 支持并发下载以提升效率。
- 可配置默认视频质量（Best / 8K / 4K / 1080p / 720p）。
- 支持下载字幕并封装软字幕。
- 支持下载并封装多音轨音频。
- 在信息可用时，自动为音频文件写入媒体元数据（封面、标题、歌手、专辑）。
- 音频模式可选自动转换为 MP3，并在可能情况下跟随源音频码率。
- 如果未启用 MP3 转换，默认下载最佳质量的 M4A；若无 M4A，则下载其他最佳可用音频格式。
- 下载播放列表时自动创建子目录存放对应文件。
- 支持可自定义命名模板与变量拼接。
- 支持 Cookies 输入，用于需要登录或反爬验证场景。
- 支持代理配置（HTTP / HTTPS / SOCKS5 / SOCKS5H）。
- 支持复制失败任务日志，便于排查问题。
- 支持外观模式（Auto / Light / Dark）。
- 支持多语言界面。
- 支持 macOS 与 Windows。

## 截图

<p align="center">
  <img src="screenshots/01.png" alt="screenshot 01" width="49%" />
  <img src="screenshots/02.png" alt="screenshot 02" width="49%" />
</p>

## 下载

> [!IMPORTANT]
> 在 macOS 首次将 ytdui.app 拖入 Applications 文件夹后，需要先移除隔离属性，才能正常打开和使用：
> `xattr -rd com.apple.quarantine /Applications/ytdui.app`

### 👉 [下载最新版本](https://github.com/pokoblin/ytdui/releases/latest)

## 法律免责声明

### 1. 一般说明

**ytdui**（下称“本软件”）是一个开源图形界面（GUI）工具，用于便捷使用 `yt-dlp` 与 `ffmpeg` 等技术组件。本软件按“现状”提供，不附带任何形式的明示或暗示担保。

### 2. 使用目的

本软件仅用于**个人、教育与归档**用途。开发者不鼓励、支持或认可任何未经授权的受版权保护内容下载、分发或商业化使用行为。

### 3. 服务条款与法律合规

使用本软件即表示你知悉并同意：遵守以下规则是你的个人责任：

- YouTube（Google LLC）的服务条款；
- 你所在司法辖区的版权法律法规；
- 任何第三方内容的授权许可条款。

### 4. 不规避数字版权保护（DRM）

本软件仅作为技术封装层，**不会**绕过、解密或规避任何数字版权管理（DRM）或技术保护措施。它仅对底层开源库（`yt-dlp`）可访问的内容提供下载能力。

### 5. 无关联声明

**ytdui** 是独立项目，与 YouTube、Google LLC 及其任何子公司不存在任何关联，亦未获得其授权、维护、赞助或认可。所有商标、服务标志和商品名称均归其各自所有者所有。

### 6. 责任限制

在任何情况下，开发者均不对因使用或无法使用本软件而引发的任何直接、间接、附带或后果性损害承担责任，也不对用户行为引发的法律问题承担责任。

## License

MIT License
