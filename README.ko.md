<div align="center">

# gemini-dock

**초경량 Rust + Tauri v2 AI 데스크톱 워크스페이스 — 커스텀 `#0B0E14` 프레임리스 다크 UI, 4워커 스웜, 80% 자동 압축 CTX 게이지, 공식 `@google/gemini-cli` 및 로컬 OpenAI API 지원**

**[English](README.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [Español](README.es.md)**

[![CI Build](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Google ToS](https://img.shields.io/badge/Google%20ToS-Reviewed%202026--12--07-2ea44f.svg)](#구글-약관-준수-및-프롬프트-인젝션-방어)

</div>

---

## Windows 11 실기기 실행 화면 (`v0.4.1`)

![gemini-dock Windows 11 실기기 화면](docs/assets/preview_desktop.png)

> Windows 11 실기기에서 `v0.4.1` `gemini-dock-windows-x86_64.exe`(`7.37 MB`)를 직접 실행해 캡처한 화면입니다. 하얀 Windows 기본 타이틀바와 바탕화면 비침을 완전히 제거하고, 38px 커스텀 `#0B0E14` 타이틀바와 불투명 다크 캔버스를 적용했습니다.

---

## 주요 기능 (`v0.4.1`)

- **Tauri v2 + React + Tailwind CSS 커스텀 타이틀바**: `decorations: false`, `transparent: false`로 하얀 기본 상단바와 반투명 비침을 완전히 차단하고, `[연결 상태 점 · gemini-dock · CTX % / 80% 자동 압축 게이지 · 패널 토글 · 창 제어]`를 38px `#0B0E14` 상단바에 통합했습니다.
- **52px 슬림 레일 + 접이식 우측 작업 패널**: 좌측 52px 레일(`새 채팅 · 4워커 스웜 · SKILL.md · 파일 변경 이력/1클릭 되돌리기 · 설정`)과 기본 접힘 상태의 우측 `Diff · 터미널` 패널을 제공합니다.
- **빠른 시작 카드 + 드래그 앤 드랍 입력창**: `코드 리뷰 · 버그 수정 · 폴더 분석` 빠른 시작 카드 3종과 하단 `#161B26` 입력창(`+` 첨부, 모델 선택 칩, `[단독 | 4워커 스웜]` 스위치, `#3B82F6` 파란 전송 버튼)을 제공합니다.
- **네이티브 Rust 코어 100% 재사용**: `dock-core`, `dock-backend`, `dock-platform`의 Win32 Job Object / Linux `setpgid` 프로세스 격리, 파일 락, 체크포인트 되돌리기, `SKILL.md` 로더를 Tauri Command로 직접 연결했습니다.

---

## 빠른 시작 (5줄 이내)

### 방법 1: 비개발자용 `.exe` 원클릭 다운로드 (Rust 설치 불필요)
1. [GitHub Releases](https://github.com/ihwiyun/gemini-dock/releases/latest)에서 **`gemini-dock-windows-x86_64.exe`** (`7.37 MB`)를 내려받습니다.
2. 공식 Gemini CLI가 없다면 터미널에 `npm install -g @google/gemini-cli`를 입력한 뒤 `gemini`로 한 번 로그인합니다.
3. `gemini-dock-windows-x86_64.exe`를 더블클릭해 바로 실행하세요.

### 방법 2: 소스에서 직접 빌드
```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
npm --prefix crates/dock-ui/frontend install && npm --prefix crates/dock-ui/frontend run build
cargo build --release --bin gemini-dock
```

---

## 구글 약관 준수 및 프롬프트 인젝션 방어

- **구글 약관 준수 설계 (2026년 12월 7일 기준 검토)**: 비공식 OAuth 토큰 추출, 비공개 API 리버스 엔지니어링, Antigravity/IDE 후킹 코드는 **단 1줄도 포함하지 않습니다.** 오직 구글 공식 오픈소스 [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli)(Apache-2.0) 실행 또는 로컬 OpenAI 호환 서버 연결만 지원합니다.
  > **유의사항**: 본 프로젝트는 **2026년 12월 7일 기준** 구글 서비스 약관 및 정책을 준수하도록 설계되었으나, 외부 정책은 예고 없이 변경될 수 있으므로 향후에도 완벽하고 절대적인 약관 준수를 보장하지는 않습니다. 사용자는 최신 정책 준수 여부를 스스로 확인하고 사용할 책임이 있습니다.
- **프롬프트 인젝션 다층 방어**: `canonicalize()` 경로 탈출 차단, `<untrusted_data>` 물리적 경계 태깅, 파괴적·오염 셸 명령 **UI 승인 카드(`허용 / 거부`)** 강제.

---

## 라이선스

**GNU General Public License v3.0 (GPL-3.0)** — 전문은 [LICENSE](LICENSE)를 확인하세요.

<div align="center">

### ⭐ `gemini-dock`이 마음에 드셨다면 Star를 눌러 주세요!

</div>
