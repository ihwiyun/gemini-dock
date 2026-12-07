<div align="center">

# gemini-dock

**초경량 순수 Rust (`egui 0.29`) AI 데스크톱 워크스페이스 & 우측 도킹 사이드바 — 단일 `.exe`, 프레임리스 `#0B0E14` 다크 UI, 3단 백엔드(`gemini` · `agy` · 로컬 LLM), 전송 전 비밀키 가드, SQLite FTS5 검색, 5개국어 지원.**

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

[![CI Build](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Pure Rust](https://img.shields.io/badge/Rust-Pure%20egui%200.29-orange.svg)](#왜-gemini-dock인가)
[![Google ToS](https://img.shields.io/badge/Google%20ToS-Reviewed%202026--12--07-2ea44f.svg)](#구글-약관-준수-및-보안)

</div>

---

## 실시간 기능 데모 (`v0.4.0`)

<div align="center">
  <img src="docs/screenshots/demo.gif" alt="gemini-dock v0.4.0 데모" width="900" />
</div>

### 한국어 UI 프리뷰 (`preview-ko.png`)
![gemini-dock 한국어 프리뷰](docs/screenshots/preview-ko.png)

> OS 바탕화면 노출 0%: 앱 자체 `egui 0.29` 프레임버퍼(`--screenshot-lang ko`)에서 직접 캡처했습니다.

---

## 왜 `gemini-dock`인가?

| 항목 | Electron / 웹뷰 AI 앱 | `gemini-dock` v0.4.0 (순수 Rust) |
| :--- | :--- | :--- |
| **런타임** | Chromium / WebView2 | **100% 순수 Rust (`egui 0.29`) 단일 실행 파일** |
| **창 디자인** | 하얀 Windows 기본 상단바 | **34px 커스텀 `#0B0E14` 상단바 + 6px 8방향 Windows 리사이즈 해결** |
| **3단 백엔드** | 단일 벤더 종속 | **`Gemini CLI (gemini)` · `Antigravity (agy)` · `로컬 OpenAI LLM`** |
| **한도 자동 우회** | 429/타임아웃 시 중단 | **자동 폴백 체인 (`Pro -> Flash -> agy -> 로컬 LLM`)** |
| **비밀키 유출 방지** | 없음 | **전송 전 정규식 가드(`AIza`/`ghp_`/`sk-`/`xoxb-`) + 1클릭 마스킹** |
| **대화·코드 검색** | 크래시 시 유실 / 느림 | **내장 SQLite FTS5 + `ignore` 0.05초 `Ctrl+K` 통합 검색** |
| **포커스·전체화면 배려** | 콘솔 깜빡임 / 게임 가림 | **`CREATE_NO_WINDOW` + 타 앱 전체화면 시 Always-on-top 자동 양보** |
| **다국어 & CJK 폰트** | 영어 전용 / □ 깨짐 | **5개국어 UI (`en`/`ko`/`ja`/`zh-CN`/`es`) + OS CJK 폰트 폴백** |
| **텔레메트리 / 라이선스** | 수집 기본 활성 | **텔레메트리 0줄 · GPL-3.0** |

---

## 단축키 및 명령어

| 단축키 / 명령어 | 기능 |
| :--- | :--- |
| **`Alt + Space`** *(설정에서 변경 가능)* | 전역 창 토글 (PowerToys 충돌 시 변경 가능) |
| **`@`** | 워크스페이스 파일(`ignore`), `SKILL.md`, `@clipboard`, `@git_diff`, `@recent_errors` 자동완성 |
| **`/`** | 슬래시 명령: `/find`, `/undo`, `/model`, `/compact`, `/lang`, `/clear` |
| **`Ctrl + K`** | 과거 대화(SQLite FTS5) + 워크스페이스 코드 통합 검색 |
| **`Ctrl + V`** | 클립보드 이미지 붙여넣기 → 썸네일 칩 + 멀티모달 전달 |
| **`Ctrl + Shift + E`** | 에러 1초 스냅 (클립보드 에러 로그 + `git diff --stat` 자동 첨부) |
| **`Esc`** | 0.1초 즉시 정지 (`TerminateJobObject` / `killpg` 프로세스 트리 종료) |
| **`Enter` / `Shift+Enter`** | 전송 (실행 중에는 Mid-run Steer 끼어들기 큐 예약) / 줄바꿈 |

---

## 빠른 시작

### 방법 1: 단일 `.exe` 바로 실행 (Rust 설치 불필요)
1. [GitHub Releases](https://github.com/ihwiyun/gemini-dock/releases/latest)에서 **`gemini-dock-windows-x86_64.exe`** 를 내려받습니다.
2. 공식 CLI가 없다면 `npm install -g @google/gemini-cli`로 설치하거나 로컬 OpenAI 서버(`http://127.0.0.1:8080`)를 연결합니다.
3. `gemini-dock-windows-x86_64.exe`를 더블클릭해 바로 실행하세요.

### 방법 2: 소스에서 빌드
```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
cargo build --release --bin gemini-dock
./target/release/gemini-dock
```

---

## 구글 약관 준수 및 보안

- **구글 약관 준수 설계 (2026년 12월 7일 기준 검토)**: 비공식 OAuth 토큰 탈취, 비공개 API 리버스 엔지니어링, IDE 후킹 코드는 **단 1줄도 포함하지 않습니다.** 오직 공식 CLI(`@google/gemini-cli`, `agy`) 실행 또는 로컬 OpenAI 호환 API만 지원합니다.
  > **유의사항**: 본 프로젝트는 **2026년 12월 7일 기준** 구글 서비스 약관을 준수하도록 설계되었으나, 외부 정책은 예고 없이 변경될 수 있으므로 향후에도 완벽하고 절대적인 약관 준수를 보장하지는 않습니다. 사용자는 최신 정책 준수 여부를 스스로 확인하고 사용할 책임이 있습니다.
- **다층 보안**: `canonicalize()` 경로 탈출 차단, `<untrusted_data>` 경계 태깅, 위험 셸 명령 UI 승인 카드, Win32 Job Object / Linux `setpgid` 격리, 전송 전 비밀키 가드.

---

## 라이선스

**GNU General Public License v3.0 (GPL-3.0)** — [LICENSE](LICENSE) 참조.

<div align="center">

### ⭐ `gemini-dock`이 유용했다면 Star를 눌러 주세요!

</div>
