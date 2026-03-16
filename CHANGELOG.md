# ytdui Changelog

## v0.2.0 - 20260316

- Adds a one-command local setup flow for runtime binaries via `pnpm binaries:fetch`.
- Adds unified version management commands, including explicit version setting and version sync.
- Documents local development workflows more clearly in `DEVELOPMENT.md`.

## v0.1.9 - 20260315

- Improves audio track selection logic for multi-audio downloads.
- Fixes version management consistency for the About page and project metadata.

## v0.1.8 - 20260315

- Improves release workflow reliability by adding retry logic for runtime binary downloads.
- Falls back to system `ffmpeg` in Linux CI builds when upstream archive downloads fail.
- Improves binary path resolution in packaged builds.
- Adds single-video title fallback resolution for better task title display.
- Improves subtitle conversion and embedding handling.
- Refines audio track selection behavior for download tasks.

## v0.1.7 - 20260314

- Adds more robust handling for the "all existing audio tracks" option.
- Improves multi-audio deduplication behavior.
- Adds a dedicated post-processing / packaging task status.
- Hardens file cleanup and delete-with-files behavior across platforms.
- Improves cleanup of incomplete downloads and related sidecar files.
- Refines i18n labels and settings behavior for multi-audio options.
- Replaces the Windows installer package with a portable ZIP build.

## v0.1.6 - 20260313

- Pins `yt-dlp` and `ffmpeg` download sources in CI.
- Adds SHA256 verification for bundled runtime binaries on all target platforms.
- Updates bundled third-party binary notices in the project license.
- Adds Simplified Chinese and Traditional Chinese README translations.

## v0.1.5 - 20260312

- Improves first-launch download directory authorization handling on macOS.
- Adds clearer macOS quarantine removal guidance for downloaded app bundles.

## v0.1.4 - 20260310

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
