# ytdui

[English](https://github.com/pokoblin/ytdui/blob/main/README.md) | [简体中文](https://github.com/pokoblin/ytdui/blob/main/README_ZH_CN.md) | [繁體中文](https://github.com/pokoblin/ytdui/blob/main/README_ZH_TW.md) | [日本語](https://github.com/pokoblin/ytdui/blob/main/README_JA.md) | 한국어 | [Español](https://github.com/pokoblin/ytdui/blob/main/README_ES.md)

이 앱은 AI 기반의 Vibe Coding 방식으로 개발되었으며, 다음 오픈소스 프로젝트를 기반으로 만들어졌습니다.

- [Rust](https://rust-lang.org/)
- [Tauri](https://github.com/tauri-apps/tauri)
- [yt-dlp](https://github.com/yt-dlp/yt-dlp)
- [ffmpeg](https://github.com/FFmpeg/FFmpeg)

## 주요 기능

- 비디오 및 오디오 다운로드 지원.
- 여러 URL 일괄 입력과 YouTube 재생목록 다운로드 지원(한 번의 제출당 재생목록 1개).
- 병렬 다운로드로 성능 향상.
- 기본 비디오 화질 설정 가능(Best / 8K / 4K / 1080p / 720p).
- 자막 다운로드 및 소프트 자막 삽입 지원.
- 다중 오디오 트랙 다운로드 및 삽입 지원.
- 정보가 있을 경우 오디오 파일에 메타데이터 자동 삽입(커버, 제목, 아티스트, 앨범).
- 오디오 모드에서 MP3 자동 변환 지원, 가능하면 원본 비트레이트를 따름.
- MP3 변환을 끄면 최고 품질의 M4A를 우선 다운로드하고, 없으면 다른 최적의 오디오 형식을 다운로드.
- 재생목록 다운로드 시 전용 하위 폴더를 자동 생성.
- 파일명 템플릿과 토큰 사용자 지정 지원.
- 로그인 필요 또는 anti-bot 상황을 위한 Cookies 입력 지원.
- 프록시 설정 지원(HTTP / HTTPS / SOCKS5 / SOCKS5H).
- 문제 분석을 위해 실패한 작업 로그 복사 지원.
- 외관 모드 지원(Auto / Light / Dark).
- 다국어 UI 지원.
- macOS 및 Windows 지원.

## 스크린샷

<p align="center">
  <img src="screenshots/01.png" alt="screenshot 01" width="49%" />
  <img src="screenshots/02.png" alt="screenshot 02" width="49%" />
</p>

## 다운로드

> [!IMPORTANT]
> macOS에서 처음 `ytdui.app`을 Applications 폴더로 옮긴 뒤에는 정상적으로 실행하기 위해 격리 속성을 제거해야 합니다:
> `xattr -rd com.apple.quarantine /Applications/ytdui.app`

### 👉 [최신 버전 다운로드](https://github.com/pokoblin/ytdui/releases/latest)

## 법적 고지

### 1. 일반 정보

**ytdui**(이하 "본 소프트웨어")는 `yt-dlp`, `ffmpeg` 같은 기술 도구를 보다 편리하게 사용하기 위한 오픈소스 GUI입니다. 본 소프트웨어는 어떠한 형태의 명시적 또는 묵시적 보증 없이 있는 그대로 제공됩니다.

### 2. 사용 목적

본 소프트웨어는 **개인적, 교육적, 아카이브 목적에 한해서만** 사용하도록 설계되었습니다. 개발자는 저작권 보호 콘텐츠의 무단 다운로드, 배포 또는 상업적 사용을 권장하거나 지지하지 않습니다.

### 3. 서비스 약관 및 법률 준수

본 소프트웨어를 사용함으로써 사용자는 다음을 준수할 책임이 본인에게 있음을 인정합니다.

- YouTube(Google LLC)의 서비스 약관
- 사용자의 거주 지역에 적용되는 저작권 관련 법률 및 규정
- 제3자 콘텐츠의 라이선스 조건

### 4. DRM 우회 금지

본 소프트웨어는 기술적 래퍼 역할만 하며, 어떠한 DRM(디지털 권리 관리) 또는 기술적 보호 조치도 **우회, 복호화 또는 무력화하지 않습니다**. 기반 오픈소스 라이브러리(`yt-dlp`)를 통해 기술적으로 접근 가능한 콘텐츠의 다운로드만 지원합니다.

### 5. 비공식 프로젝트

**ytdui**는 독립 프로젝트이며 YouTube, Google LLC 또는 그 자회사와 어떠한 제휴 관계도 없고, 승인, 유지보수, 후원, 보증을 받지 않습니다. 모든 상표, 서비스 마크, 상호는 각 소유자의 자산입니다.

### 6. 책임의 제한

어떠한 경우에도 개발자는 본 소프트웨어의 사용 또는 사용 불가로 인해 발생하는 직접적, 간접적, 부수적, 결과적 손해나, 사용자의 활동으로 인해 발생하는 법적 문제에 대해 책임을 지지 않습니다.

## License

MIT License
