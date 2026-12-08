<div align="center">

<img src="docs/assets/logo.png" alt="gemini-dock 로고" width="84" />

# gemini-dock

**에디터에 종속되지 않는 순수 Rust 네이티브 AI 사이드바 — JetBrains, Neovim, VS Code, Unity, 터미널 옆에 Electron 부담 없이 깔끔하게 도킹됩니다.**

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

[![CI](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![Pure Rust](https://img.shields.io/badge/Built%20with-Pure%20Rust-orange.svg)](#소스에서-직접-빌드)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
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
<summary><strong>라이트 테마, 컴팩트 사이드바, 설정 및 공식 CLI 로그인 화면 보기</strong></summary>

| 라이트 테마 | 컴팩트 우측 사이드바 |
| :---: | :---: |
| <img src="docs/screenshots/preview-light.png" alt="라이트 테마 화면" width="440" /> | <img src="docs/screenshots/preview-sidebar.png" alt="컴팩트 우측 사이드바" width="260" /> |

| 탭형 설정 화면 | 가이드 공식 CLI 로그인 |
| :---: | :---: |
| <img src="docs/screenshots/preview-settings.png" alt="탭형 설정 화면" width="440" /> | <img src="docs/screenshots/preview-login.png" alt="가이드 공식 CLI 로그인" width="440" /> |

</details>

---

## 왜 `gemini-dock`인가요?

대부분의 데스크톱 AI 앱은 채팅창 하나를 띄우기 위해 웹 브라우저 전체를 내장하거나 특정 IDE에만 묶여 있습니다. **`gemini-dock`** 은 순수 네이티브 Rust로 만든 단일 포터블 실행 파일로, **어떤 에디터나 터미널 옆에도** 가볍게 도킹되며 원클릭 **다크/라이트 테마**와 완벽한 로컬 개인정보 보호를 제공합니다.

| 항목 | `gemini-dock` | 일반 터미널 CLI | 브라우저 Gemini | Electron / IDE 전용 사이드바 |
| :--- | :--- | :--- | :--- | :--- |
| **용량 및 메모리** | 약 11 MB 단일 포터블 바이너리 & 낮은 네이티브 메모리 | 가볍지만 터미널 전용 | 브라우저 탭 리소스 소모 | 무거운 내장 브라우저 엔진 & 높은 메모리 점유 |
| **에디터 호환성** | JetBrains, Neovim, VS Code, Unity, 터미널 어디서나 | 터미널 창에 한정 | 별도 브라우저 창 전환 필요 | 특정 IDE 한 곳에 종속 |
| **스크린샷 & 에러 스냅** | `Ctrl+V` 이미지 붙여넣기 & `Ctrl+Shift+E` 1초 에러+diff 스냅 | 텍스트 중심 | 수동 파일 첨부 및 복사/붙여넣기 | 플러그인마다 상이 |
| **코드 카드 & 핸드오프** | 구문 강조 코드 카드, 원클릭 복사 & **핸드오프 복사** | 일반 터미널 텍스트 | 워크스페이스 맥락 없는 수동 복사 | 특정 에디터 내부로 제한 |
| **보안 및 되돌리기** | 전송 전 시크릿 가드 + 시각적 Diff + **원클릭 Undo** | 수동 확인 | API 키 유출 위험, 로컬 되돌리기 없음 | 도구마다 상이 |
| **할당량 제한 대응** | 자동 폴백 (`Gemini Pro` → `Flash` → `agy` → 로컬 AI) | 수동 재시도/전환 | 수동 모델 변경 | 대개 단일 제공자 |
| **개인정보 & 검색** | 100% 로컬 기록 검색(`Ctrl+K`), 텔레메트리 없음 | 설정에 따라 다름 | 클라우드 기록 중심 | 원격 수집 포함 사례 다수 |

---

## 주요 기능

- **차분한 다크 & 라이트 테마**: 한 번의 클릭으로 깔끔한 라이트/다크 테마를 전환하며, 읽기 쉬운 구문 강조 코드 카드와 원클릭 **복사** 버튼을 제공합니다.
- **내장 슬래시 워크플로우**: `/` 를 입력해 세션 중심 워크플로우를 바로 실행하세요 — `/swarm` (고정 4슬롯이 아닌 작업 규모에 맞춘 동적 병렬 하위 작업), `/boost` (심층 사고 모드), `/plan` (단계별 계획 수립), `/grill-me` (대화형 설계 인터뷰), `/review` (자동 Diff 리뷰), `/fix` (에러+Diff 원인 진단).
- **원클릭 설치 및 로그인 & 3종 백엔드 자동 폴백**: 별도 PATH 탐색 없이 공식 **Gemini CLI(`gemini`)** 를 자동 감지하고 원클릭 **설치 및 로그인**을 지원합니다. **Antigravity CLI(`agy`)** 및 **로컬 OpenAI 호환 AI**(Ollama, LM Studio, llama.cpp) 연결 테스트와 속도 제한 자동 폴백도 제공합니다.
- **선택형 에이전트 자동 편집(Auto-Edit) & 시크릿 가드**: 기본은 안전한 **읽기/제안** 모드이며, 필요할 때 **Auto-Edit** 를 켜면 자동 Git 체크포인트 + 시각적 Diff + **원클릭 되돌리기(Undo)** 보호 아래 공식 Gemini CLI가 로컬 파일을 직접 수정합니다. 전송 전 시크릿 가드가 API 키나 토큰 유출도 원클릭으로 차단합니다.
- **스마트 `@` 컨텍스트, `Ctrl+V` 스크린샷 & `Ctrl+K` 로컬 검색**: `@` 로 파일·스킬·`@clipboard`·`@git_diff` 를 첨부하고, `Ctrl+V` 로 스크린샷을 바로 붙여넣거나 `Ctrl+Shift+E` 로 1초 에러 스냅을 첨부하세요. `Ctrl+K` 로 과거 대화와 프로젝트 코드를 밀리초 단위로 로컬 검색합니다.
- **작업 및 게임 방해 없음 + 5개 언어**: 백그라운드 명령이 창 포커스를 뺏지 않으며, 전체 화면 게임이나 영상 실행 시 '항상 위'가 자동으로 양보합니다. **한국어, English, 日本語, 简体中文, Español** 5개 언어를 기본 지원합니다.

---

## Antigravity & Claude Code와 함께 쓰기

이미 **Antigravity**나 **Claude Code**를 사용 중이라면 별도 중복 설정 없이 자연스럽게 연동됩니다:

1. **스킬 & MCP 자동 탐지**: 기존 Gemini, Antigravity, Claude Code 스킬(`SKILL.md`)과 읽기 전용 MCP 서버 설정을 자동으로 불러와 `@` 및 `/` 자동완성에 출처 배지와 함께 표시합니다.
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

1. **설치 (1줄 명령 또는 포터블 다운로드)**:
   - **Windows (PowerShell, 관리자 권한 불필요)**:
     ```powershell
     irm https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.ps1 | iex
     ```
   - **Linux**:
     ```bash
     curl -fsSL https://raw.githubusercontent.com/ihwiyun/gemini-dock/main/scripts/install.sh | sh
     ```
   - **또는 포터블 직접 다운로드**: [최신 릴리스](https://github.com/ihwiyun/gemini-dock/releases/latest)에서 **`gemini-dock-windows-x86_64.exe`** 또는 **`gemini-dock-linux-x86_64`** (`SHA256SUMS.txt` 포함)를 내려받으세요.
2. **실행 및 백엔드 연결 (가이드 설정)**: `gemini-dock` 을 실행한 뒤 상단 백엔드 표시줄이나 **설정 → 계정 및 백엔드**를 여세요:
   - **Google Gemini (추천)**: **설치 및 로그인** (이미 설치된 경우 **공식 Gemini CLI로 로그인**) 버튼만 누르세요 — 별도 PATH 설정을 찾지 않아도 공식 CLI 위치를 자동 탐지하며, 계정 인증은 Google 공식 CLI 내부에서만 처리됩니다.
   - **Antigravity CLI (`agy`)**: 설치되어 있으면 자동 감지되며 **연결 테스트**로 바로 확인할 수 있습니다.
   - **로컬 AI**: 로컬 서버 주소(예: Ollama `http://127.0.0.1:11434/v1`, LM Studio `http://127.0.0.1:1234/v1`)를 입력하고 **연결 테스트**를 누르세요.
3. **언제든 호출**: 작업 중 언제든 **`Alt + Space`** 를 눌러 `gemini-dock` 을 열거나 숨기세요.

### 소스에서 직접 빌드

안정판 [Rust 툴체인](https://rustup.rs/)이 필요합니다:

```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
cargo build --release --bin gemini-dock
```

Linux 환경에서는 먼저 GTK/Wayland/X11 개발 패키지를 설치해 주세요(정확한 `apt` 목록은 [`.github/workflows/ci.yml`](.github/workflows/ci.yml) 참고).

---

## 유용한 단축키

| 단축키 | 기능 |
| :--- | :--- |
| **`Alt + Space`** | 어디서나 `gemini-dock` 열기/숨기기 *(설정에서 변경 가능)* |
| **`@`** | 작업 폴더 파일, 스킬, `@clipboard`, `@git_diff` 첨부 |
| **`/`** | 내장 워크플로우(`/swarm`, `/boost`, `/plan`, `/grill-me`, `/review`, `/fix`), 명령어(`/find`, `/undo`, `/model`, `/lang`, `/clear`) 및 스킬 실행 |
| **`Ctrl + K`** | 과거 대화 기록 및 로컬 프로젝트 파일 즉시 검색 |
| **`Ctrl + V`** | 클립보드 스크린샷 바로 첨부 |
| **`Ctrl + Shift + E`** | 1초 에러 스냅 (클립보드 에러 로그 + 현재 `git diff` 자동 첨부) |
| **`Esc`** | 실행 중인 작업 즉시 중단 또는 열린 패널 닫기 |

---

## 개인정보, Google 약관 및 상표 고지

- **비공식 프로젝트 및 상표 고지**: **본 프로젝트는 비공식 오픈소스 프로젝트이며 Google LLC와 제휴, 보증 또는 후원 관계가 없습니다. Gemini는 Google LLC의 상표입니다.** (Unofficial open-source project; not affiliated with, endorsed by, or sponsored by Google LLC. Gemini is a trademark of Google LLC.) 그 외 언급된 모든 제품명과 상표는 각 소유권자의 자산이며 상호 운용성 설명을 위해서만 표기되었습니다.
- **100% 로컬 동작 & 텔레메트리 없음**: `gemini-dock` 은 사용 데이터를 수집하거나 외부로 전송하지 않으며, 모든 대화 기록과 검색 인덱스를 사용자 기기에만 로컬 저장합니다.
- **공식 CLI만 사용**: `gemini-dock` 에는 비공식 OAuth 토큰 추출, 비공개 API 역공학, IDE 후킹 코드가 **전혀** 포함되어 있지 않습니다. 사용자가 직접 설치한 공식 [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli) / `agy` CLI를 실행하거나 사용자가 지정한 로컬 OpenAI 호환 AI 서버에만 연결합니다.
  > *참고: 2026년 12월 7일 기준 Google 서비스 약관을 준수하도록 설계되었습니다. 제3자 정책은 예고 없이 변경될 수 있으므로 영구적인 준수를 보장할 수 없으며, 최신 약관 확인 책임은 사용자에게 있습니다.*

---

## 라이선스

**GNU General Public License v3.0 (GPL-3.0)** 으로 배포됩니다. 자세한 내용은 [LICENSE](LICENSE) 및 오픈소스 고지([NOTICE](NOTICE))를 확인하세요.

<div align="center">

### ⭐ 빠르고 깔끔한 네이티브 AI 사이드바가 마음에 드셨다면 Star를 눌러주세요!

</div>
