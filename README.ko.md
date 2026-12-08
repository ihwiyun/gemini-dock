<div align="center">

<img src="docs/assets/logo.png" alt="gemini-dock 로고" width="84" />

# gemini-dock

**에디터에 종속되지 않는 순수 Rust 네이티브 AI 사이드바 — API 키·Node.js 없이 Gemini 웹으로 바로 시작하거나 직접 실행(API·로컬 AI·CLI)으로 전환해 어떤 에디터 옆에도 Electron 부담 없이 깔끔하게 도킹됩니다.**

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

[![CI](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![Pure Rust](https://img.shields.io/badge/Built%20with-Pure%20Rust-orange.svg)](#소스에서-직접-빌드)
[![License: GPL-3.0-only](https://img.shields.io/badge/License-GPL--3.0--only-blue.svg)](LICENSE)
[![Zero Telemetry](https://img.shields.io/badge/Telemetry-Zero-brightgreen.svg)](#개인정보-google-약관-및-상표-고지)

</div>

---

## 미리 보기

<div align="center">
  <img src="docs/screenshots/demo.gif" alt="gemini-dock 데모" width="880" />
</div>

<details open>
<summary><strong>5개 기본 내장 언어 화면 미리 보기</strong></summary>

| 한국어 | English | 日本語 | 简体中文 | Español |
| :---: | :---: | :---: | :---: | :---: |
| [한국어 보기](docs/screenshots/preview-ko.png) | [English 보기](docs/screenshots/preview-en.png) | [日本語 보기](docs/screenshots/preview-ja.png) | [简体中文 보기](docs/screenshots/preview-zh-CN.png) | [Español 보기](docs/screenshots/preview-es.png) |

![gemini-dock 한국어 작업 화면](docs/screenshots/preview-ko.png)

</details>

<details>
<summary><strong>라이트 테마, 컴팩트 사이드바, 2단 설정 및 연결·로그인 화면 보기</strong></summary>

| 라이트 테마 | 컴팩트 우측 사이드바 |
| :---: | :---: |
| <img src="docs/screenshots/preview-light.png" alt="라이트 테마 화면" width="440" /> | <img src="docs/screenshots/preview-sidebar.png" alt="컴팩트 우측 사이드바" width="260" /> |

| 2단 설정 대화상자 | 연결 및 로그인 설정 |
| :---: | :---: |
| <img src="docs/screenshots/preview-settings.png" alt="2단 설정 대화상자" width="440" /> | <img src="docs/screenshots/preview-login.png" alt="연결 및 로그인 설정" width="440" /> |

</details>

---

## 왜 `gemini-dock`인가요?

대부분의 데스크톱 AI 앱은 채팅창 하나를 띄우기 위해 웹 브라우저 전체를 내장하거나 특정 IDE에만 묶여 있습니다. **`gemini-dock`** 은 순수 네이티브 Rust로 만든 단일 포터블 실행 파일로, **어떤 에디터나 터미널 옆에도** 가볍게 도킹되며 원클릭 **다크/라이트 테마**와 완벽한 로컬 개인정보 보호를 제공합니다.

| 항목 | `gemini-dock` | 일반 터미널 CLI | 브라우저 Gemini | Electron / IDE 전용 사이드바 |
| :--- | :--- | :--- | :--- | :--- |
| **API 키 없는 즉시 시작** | **Gemini 웹 모드로 설치 즉시 사용**(API 키·Node.js 불필요) + 직접 실행(API·로컬 AI·CLI) | API 키·기업 계정 및 Node.js 필요 | 웹 로그인만 지원(로컬 파일·규칙·스킬 미연동) | 전용 계정 또는 API 키 필요 |
| **용량 및 메모리** | 약 11 MB 단일 포터블 바이너리 & 낮은 네이티브 메모리 | 가볍지만 터미널 전용 | 브라우저 탭 리소스 소모 | 무거운 내장 브라우저 엔진 & 높은 메모리 점유 |
| **에디터 호환성** | JetBrains, Neovim, VS Code, Unity, 터미널 어디서나 | 터미널 창에 한정 | 별도 브라우저 창 전환 필요 | 특정 IDE 한 곳에 종속 |
| **스크린샷 & 에러 스냅** | `Ctrl+V` 이미지 붙여넣기 & `Ctrl+Shift+E` 1초 에러+diff 스냅 | 텍스트 중심 | 수동 파일 첨부 및 복사/붙여넣기 | 플러그인마다 상이 |
| **코드 카드 & 핸드오프** | 구문 강조 코드 카드, 원클릭 복사, **핸드오프 복사** & **Gem 지침 복사** | 일반 터미널 텍스트 | 워크스페이스 맥락 없는 수동 복사 | 특정 에디터 내부로 제한 |
| **보안 및 되돌리기** | 전송 전 시크릿 가드 + 시각적 Diff + **원클릭 Undo** | 수동 확인 | API 키 유출 위험, 로컬 되돌리기 없음 | 도구마다 상이 |
| **할당량 제한 대응** | Gemini 웹 + 직접 실행 자동 폴백 (`Gemini Pro` → `Flash` → `agy` → 로컬 AI) | 수동 재시도/전환 | 수동 모델 변경 | 대개 단일 제공자 |
| **개인정보 & 검색** | 100% 로컬 기록 검색(`Ctrl+K`), 텔레메트리 없음 | 설정에 따라 다름 | 클라우드 기록 중심 | 원격 수집 포함 사례 다수 |

---

## 주요 기능

- **Gemini 웹 모드 (기본 · API 키 불필요 · CLI 불필요 · Node.js 불필요)**: 사용자가 이미 사용 중인 정품 **Chrome, Edge, Brave, Chromium** 브라우저를 깔끔한 프레임 없는 `--app=https://gemini.google.com/app` 창으로 열어 `gemini-dock` 과 나란히 정렬합니다. WebView 차단 없이 **Google 로그인·2단계 인증(2FA)·패스키**가 100% 네이티브로 동작하며, **스킬(`SKILL.md`)**, **규칙(`AGENTS.md` / `GEMINI.md` / `CLAUDE.md`)**, **조합 가능한 7종 워크플로(`/goal`..`/fix`)**, **`@파일` 로컬 코드 번들링**, **시크릿 가드 마스킹**, **원클릭 Gem 지침 복사**, **검색 가능한 로컬 대화 기록**(클립보드 원클릭 답변 보관 포함)이 Gemini 웹과 완벽하게 연동됩니다.
- **직접 실행 모드 (파워 유저) & 즉시 2모드 전환**: 입력창에서 언제든 **Gemini 웹**과 **직접 실행**을 오가며 스트리밍 대화를 사용할 수 있습니다. **공식 `GEMINI_API_KEY`**([Google AI Studio](https://aistudio.google.com/apikey) 무료 티어 · 터미널/Node.js 불필요), 100% 오프라인 **로컬 AI**(Ollama, LM Studio, llama.cpp), **[Antigravity CLI(`agy`)](https://antigravity.google)**, 그리고 **공식 Gemini CLI**(Vertex AI·기업 계정 지원; Google이 개인용 Gemini Code Assist OAuth 로그인을 종료함)와 자동 폴백을 모두 지원합니다.
- **2단 설정, 폴더별 세션 그룹 & 차분한 다크/라이트 테마**: 깔끔한 **2단 설정 화면**에서 언어, 라이트/다크 테마, 전역 단축키(변경 및 켜기/끄기), 허용 폴더, 모드 전환 및 백엔드 테스트를 한눈에 관리하고, **폴더별로 묶인 사이드바 세션**, 구문 강조 코드 카드, 원클릭 **복사** 버튼을 사용하세요.
- **탭형 스킬·규칙·워크플로 패널, Gem 지침 복사 & 네이티브 폴더 선택기**: 전용 **스킬 / 규칙 / 워크플로** 패널에서 인라인으로 새 스킬·규칙을 생성(**취소** 가능)하고, 전용 사용자 항목 안전 **삭제**, **모두 해제**, 원클릭 **Gem 지침으로 복사**, 원클릭 **폴더 열기**, 프로젝트 `AGENTS.md` / `GEMINI.md` / `CLAUDE.md` 자동 탐지 및 OS 네이티브 폴더 선택기를 사용하세요.
- **조합 가능한 7종 슬래시 워크플로 & 편의 명령어**: Gemini 웹과 직접 실행 모드 모두에서 `/` 로 칩을 자유롭게 조합해 실행하세요 — `/goal` (목표 끝까지 완수), `/swarm` (병렬 하위 작업 또는 다각도 전문가 분석), `/boost` (심층 사고 모드), `/plan` (단계별 계획 수립), `/grill-me` (대화형 설계 인터뷰), `/review` (자동 Diff 리뷰), `/fix` (에러+Diff 원인 진단) 및 `/compact`, `/find`, `/undo`, `/model`, `/lang`, `/clear`.
- **선택형 에이전트 자동 편집(Auto-Edit) & 시크릿 가드**: 기본은 안전한 **읽기/제안** 모드이며, 직접 실행 모드에서 **Auto-Edit** 를 켜면 자동 Git 체크포인트 + 시각적 Diff + **원클릭 되돌리기(Undo)** 보호 아래 공식 Gemini CLI가 로컬 파일을 직접 수정합니다. 전송 전 시크릿 가드가 두 모드 모두에서 본문과 첨부 텍스트 파일의 API 키·토큰을 감지해 원클릭으로 마스킹합니다.
- **스마트 `@` 컨텍스트, `Ctrl+V` 스크린샷 & 탭형 `Ctrl+K` 로컬 검색**: `@` 로 파일·스킬·`@clipboard`·`@git_diff`·`@recent_errors` 를 첨부하고, `Ctrl+V` 로 스크린샷 붙여넣기, `Ctrl+Shift+E` 로 1초 에러 스냅을 첨부하세요. 탭형 `Ctrl+K` (**`대화`** / **`파일명`** / **`파일 내용`**)로 로컬 기록과 코드를 밀리초 단위로 검색합니다.
- **작업 및 게임 방해 없음 + 5개 언어**: 백그라운드 명령이 창 포커스를 뺏지 않으며, 전체 화면 게임이나 영상 실행 시 '항상 위'가 자동으로 양보합니다. **한국어, English, 日本語, 简体中文, Español** 5개 언어를 기본 지원합니다.

---

## Antigravity & Claude Code와 함께 쓰기

이미 **Antigravity**나 **Claude Code**를 사용 중이라면 별도 중복 설정 없이 자연스럽게 연동됩니다:

1. **프로젝트 규칙(`AGENTS.md` / `GEMINI.md` / `CLAUDE.md`), 스킬 & 전용 폴더**: 프로젝트 지침 파일(`AGENTS.md`, `GEMINI.md`, `CLAUDE.md`), 기존 Gemini·Antigravity·Claude Code 스킬(`SKILL.md`), 그리고 원클릭 **폴더 열기**를 지원하는 `gemini-dock` 전용 스킬/규칙 폴더를 자동으로 탐지해 `@` 및 `/` 자동완성에 출처 배지와 함께 표시합니다.
2. **원클릭 구조화 핸드오프 (`Copy Handoff`)**: 모든 답변과 Diff에서 **핸드오프 복사** 버튼을 누르면 **Antigravity, Claude Code, Cursor, GitHub PR**에 바로 붙여넣을 수 있는 깔끔한 마크다운 컨텍스트가 복사됩니다.
3. **헤드리스 컴패니언 CLI & 드롭인 에이전트 스킬**: Antigravity나 Claude Code 에이전트가 터미널에서 `gemini-dock` 을 보조 도구로 바로 호출할 수 있습니다(시크릿 가드 + 자동 폴백 포함):
   ```bash
   gemini-dock ask "이 Rust 에러 처리 경로에서 누락된 예외 상황을 점검해줘"
   gemini-dock search "rate limit fallback"
   ```
   약관 준수 드롭인 스킬을 에이전트 스킬 폴더에 그대로 복사해 사용하세요:
   - **Antigravity용**: [`integrations/antigravity-skill/SKILL.md`](integrations/antigravity-skill/SKILL.md)
   - **Claude Code용**: [`integrations/claude-skill/SKILL.md`](integrations/claude-skill/SKILL.md)

---

## 3단계 빠른 시작

1. **설치 (SHA256 자동 검증 1줄 명령 또는 포터블 다운로드)**:
   - **Windows x86_64 (PowerShell, 관리자 권한 불필요 — 시작 메뉴 및 바탕화면 바로가기 자동 생성)**:
     ```powershell
     irm https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.ps1 | iex
     ```
     *(선택 사항: 바탕화면 바로가기를 건너뛰려면 미리 `$env:GEMINI_DOCK_NO_DESKTOP_SHORTCUT = "1"` 을 설정하세요. 구형 Windows 10 PowerShell 5.1에서 TLS 1.2 오류가 나면 앞에 `[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12;` 를 붙여 실행하세요. 설치 스크립트는 `SHA256SUMS.txt` 를 검증하며 체크섬이 없거나 불일치하면 안전하게 중단합니다.)*
     > **Windows SmartScreen 안내**: 릴리스 실행 파일은 GitHub Actions에서 직접 빌드한 서명 없는 오픈소스 바이너리이므로 첫 실행 시 Windows SmartScreen 경고가 표시될 수 있습니다. `SHA256SUMS.txt` 로 해시를 검증한 뒤 **추가 정보 → 실행**을 클릭하세요.
   - **Linux x86_64 (`glibc >= 2.35`, Ubuntu 22.04+ / Debian 12+ — `.desktop` 실행기 자동 등록)**:
     ```bash
     curl -fsSL https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.sh | sh
     # 또는 기본 설치된 wget 사용 (Ubuntu/Debian 기본 탑재):
     wget -qO- https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.sh | sh
     ```
     *(설치 후 `~/.local/bin` 이 `$PATH` 에 포함되어 있는지 확인하거나 `~/.local/bin/gemini-dock` 으로 바로 실행하세요. 프리빌드 바이너리는 Windows x86_64 및 Linux x86_64(`glibc >= 2.35`)를 지원하며, macOS 및 기타 아키텍처는 [소스에서 직접 빌드](#소스에서-직접-빌드)를 참고하세요.)*
   - **또는 포터블 직접 다운로드**: [최신 릴리스](https://github.com/ihwiyun/gemini-dock/releases/latest)에서 **`gemini-dock-windows-x86_64.exe`** 또는 **`gemini-dock-linux-x86_64`** (`SHA256SUMS.txt` 포함)를 내려받으세요.
2. **실행 및 모드 선택**: 시작 메뉴/바탕화면 바로가기(또는 터미널에서 `gemini-dock`)로 실행하세요:
   - **모드 1 — Gemini 웹 (기본 · API 키 불필요 · CLI 불필요 · Node.js 불필요)**:
     **Gemini 웹 열고 시작**을 누르면 정품 **Chrome / Edge / Brave** 브라우저가 깔끔한 프레임 없는 `--app=https://gemini.google.com/app` 창으로 열려 `gemini-dock` 과 나란히 정렬됩니다. 기존 **Google 로그인·2단계 인증(2FA)·패스키**가 WebView 차단 없이 그대로 동작하며, `gemini-dock` 에서 **스킬(`SKILL.md`)**, **규칙(`AGENTS.md`)**, **조합 가능한 7종 워크플로(`/goal`..`/fix`)**, **`@파일` 로컬 코드 번들링**, **시크릿 가드 마스킹**을 적용해 전송하면 안전하게 조합된 프롬프트가 클립보드에 복사되고 Gemini 웹 창으로 포커스가 이동해 `Ctrl+V` 만 누르면 됩니다. **원클릭 Gem 지침 복사**와 클립보드 답변을 **검색 가능한 로컬 기록(`Ctrl+K`)** 에 저장하는 기능도 바로 쓸 수 있습니다.
   - **모드 2 — 직접 실행 모드 (파워 유저)**:
     입력창에서 **직접 실행**으로 전환하거나 **설정 → 연결 및 로그인**에서 `gemini-dock` 내부 직접 스트리밍을 설정할 수 있습니다:
     - **공식 `GEMINI_API_KEY` (Google AI Studio — 무료 티어 · 터미널/Node.js 불필요)**: [Google AI Studio](https://aistudio.google.com/apikey)에서 무료 API 키를 발급받아 붙여넣고 **연결 및 저장**을 누르세요.
     - **로컬 AI (Ollama / LM Studio / llama.cpp — 100% 오프라인 · Node.js 불필요)**: 로컬 서버 주소(예: Ollama `http://127.0.0.1:11434/v1`, LM Studio `http://127.0.0.1:1234/v1`)를 입력하고 **연결 테스트**를 누르세요.
     - **Antigravity CLI (`agy`)**: [Antigravity](https://antigravity.google)(`agy`)를 설치하면 `gemini-dock` 이 자동으로 감지해 대화 및 속도 제한 폴백에 사용합니다.
     - **공식 Gemini CLI (`@google/gemini-cli` — Vertex AI / 기업 계정)**: Vertex AI·기업 계정 또는 `GEMINI_API_KEY` 환경에서 지원됩니다(Node.js / `npm` 필요). *참고: Google이 개인용 Gemini Code Assist의 Google OAuth 로그인을 종료했습니다. 개인 사용자는 위 **Gemini 웹 모드**, **공식 `GEMINI_API_KEY`**, **Antigravity(`agy`)**, 또는 **로컬 AI**를 이용해 주세요.*
3. **언제든 호출**: 작업 중 언제든 **`Alt + Shift + Space`** 를 눌러 `gemini-dock` 을 열거나 숨기세요 *(설정에서 단축키 변경 및 켜기/끄기 가능)*.
   > *Linux Wayland 안내*: 전역 단축키 지원 여부는 컴포지터에 따라 다릅니다. Wayland 환경에서 전역 단축키가 제한될 경우 데스크톱 환경 단축키에 `gemini-dock` 실행을 연결해 사용하세요.

### 소스에서 직접 빌드

안정판 [Rust 툴체인](https://rustup.rs/)이 필요합니다:

```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
cargo build --release --bin gemini-dock
```

Linux 환경에서는 먼저 Wayland/X11 개발 패키지를 설치해 주세요(정확한 `apt` 목록은 [`.github/workflows/ci.yml`](.github/workflows/ci.yml) 참고).

### 제거 (Uninstall)

> **데이터 보호 안내 (Windows)**: `%LOCALAPPDATA%\gemini-dock` 에는 `gemini-dock.exe` 와 함께 저장된 대화 기록(`sessions.db`) 및 설정(`settings.conf`)이 보관됩니다. 기록을 남기려면 실행 파일과 바로가기만 삭제하고, 모든 데이터를 지우려면 전체 삭제를 선택하세요.

- **Windows (PowerShell)** *(먼저 실행 중인 `gemini-dock` 을 종료하세요)*:
  ```powershell
  # 1. 실행 파일과 바로가기만 제거 (저장된 대화 기록 및 설정 유지):
  $dir = Join-Path $env:LOCALAPPDATA "gemini-dock"
  Remove-Item (Join-Path $dir "gemini-dock.exe") -Force -ErrorAction SilentlyContinue
  Remove-Item (Join-Path ([Environment]::GetFolderPath("Programs")) "gemini-dock.lnk") -Force -ErrorAction SilentlyContinue
  Remove-Item (Join-Path ([Environment]::GetFolderPath("Desktop")) "gemini-dock.lnk") -Force -ErrorAction SilentlyContinue

  # 선택 사항 — 전체 삭제 (%LOCALAPPDATA%\gemini-dock 안의 대화 기록 및 설정까지 모두 삭제):
  # Remove-Item $dir -Recurse -Force -ErrorAction SilentlyContinue

  # 다른 %VAR% 항목을 손상시키지 않고 사용자 PATH에서 안전하게 제거:
  $k = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey("Environment", $true)
  $raw = $k.GetValue("Path", "", [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
  $kept = $raw -split ';' | Where-Object { $_ -and [Environment]::ExpandEnvironmentVariables($_.Trim()).TrimEnd('\').ToLowerInvariant() -ne $dir.TrimEnd('\').ToLowerInvariant() }
  $k.SetValue("Path", ($kept -join ';'), [Microsoft.Win32.RegistryValueKind]::ExpandString)
  $k.Dispose()
  ```
- **Linux**:
  ```bash
  # 실행 파일 및 데스크톱 항목만 제거 (저장된 대화 기록 및 설정 유지):
  rm -f ~/.local/bin/gemini-dock ~/.local/share/applications/gemini-dock.desktop ~/.local/share/icons/hicolor/256x256/apps/gemini-dock.png

  # 전체 삭제 (저장된 대화 기록 및 설정까지 모두 삭제):
  rm -rf ~/.local/bin/gemini-dock ~/.local/share/applications/gemini-dock.desktop ~/.local/share/icons/hicolor/256x256/apps/gemini-dock.png ~/.config/gemini-dock ~/.local/share/gemini-dock
  ```

---

## 유용한 단축키

| 단축키 | 기능 |
| :--- | :--- |
| **`Alt + Shift + Space`** | 어디서나 `gemini-dock` 열기/숨기기 *(설정에서 변경 및 켜기/끄기 가능; Linux Wayland는 컴포지터 지원에 따름)* |
| **`@`** | 작업 폴더 파일, 스킬, `@clipboard`, `@git_diff`, `@recent_errors` 첨부 |
| **`/`** | 조합 가능한 워크플로(`/goal`, `/swarm`, `/boost`, `/plan`, `/grill-me`, `/review`, `/fix`), 명령어(`/compact`, `/find`, `/undo`, `/model`, `/lang`, `/clear`) 및 스킬 실행 |
| **`Ctrl + K`** | **`대화`** / **`파일명`** / **`파일 내용`** 탭으로 과거 기록 및 로컬 파일 즉시 검색 |
| **`Ctrl + V`** | 클립보드 스크린샷 바로 첨부 |
| **`Ctrl + Shift + E`** | 1초 에러 스냅 (클립보드 에러 로그 + 현재 `git diff` 자동 첨부) |
| **`Esc`** | 실행 중인 작업 즉시 중단 또는 열린 패널 닫기 |

---

## 개인정보, Google 약관 및 상표 고지

- **비공식 프로젝트 및 상표 고지**: **본 프로젝트는 비공식 오픈소스 프로젝트이며 Google LLC와 제휴, 보증 또는 후원 관계가 없습니다. Gemini는 Google LLC의 상표입니다.** (Unofficial open-source project; not affiliated with, endorsed by, or sponsored by Google LLC. Gemini is a trademark of Google LLC.) 그 외 언급된 모든 제품명과 상표는 각 소유권자의 자산이며 상호 운용성 설명을 위해서만 표기되었습니다.
- **100% 로컬 동작 & 텔레메트리 없음**: `gemini-dock` 은 사용 데이터를 수집하거나 외부로 전송하지 않으며, 모든 대화 기록과 검색 인덱스를 사용자 기기에만 로컬 저장합니다.
- **100% Google 약관 준수 정품 브라우저 `--app` 창 및 공식 API·CLI만 사용**: **Gemini 웹 모드**에서 `gemini-dock` 은 사용자가 설치한 정품 브라우저로 `https://gemini.google.com/app` (`--app` 모드)을 열고 로컬 클립보드에 프롬프트를 준비해 사용자가 직접 `Ctrl+V` 로 붙여넣도록 도울 뿐이며, DOM 스크래핑, 쿠키·세션 토큰 추출, 비공개 API 역공학, 합성 키 입력 주입, 원격 디버깅·자동화 플래그가 **전혀** 없습니다. **직접 실행 모드** 역시 Google 공식 Gemini API, 사용자 지정 로컬 AI 엔드포인트, 또는 사용자가 설치한 공식 [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli)(Vertex AI·기업 계정) / [Antigravity](https://antigravity.google)(`agy`) CLI만 사용하며 IDE 후킹이 없습니다. 입력한 `GEMINI_API_KEY`(또는 로컬 AI 키)는 로컬 사용자 전용 `settings.conf`(Unix `0600`)에만 보관됩니다.
  > *참고: 2026년 12월 8일 기준 Google 서비스 약관을 준수하도록 설계되었습니다. 제3자 정책은 예고 없이 변경될 수 있으므로 영구적인 준수를 보장할 수 없으며, 최신 약관 확인 책임은 사용자에게 있습니다.*

---

## 라이선스

**GNU General Public License v3.0 (GPL-3.0-only)** 으로 배포됩니다. 자세한 내용은 [LICENSE](LICENSE) 및 오픈소스 고지([NOTICE](NOTICE))를 확인하세요.

<div align="center">

### ⭐ 빠르고 깔끔한 네이티브 AI 사이드바가 마음에 드셨다면 Star를 눌러주세요!

</div>
