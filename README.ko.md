<div align="center">

# gemini-dock

**초경량 네이티브 Rust AI 데스크톱 워크스페이스 & 우측 도킹 사이드바 — 다크/라이트 2모드, Diff·터미널·플러그인 분할 패널, 공식 `@google/gemini-cli` 및 로컬 OpenAI API 지원**

**[English](README.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [Español](README.es.md)**

[![CI Build](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Google ToS](https://img.shields.io/badge/Google%20ToS-Reviewed%202026--12--07-2ea44f.svg)](#구글-약관-준수-및-프롬프트-인젝션-방어)

</div>

---

## Windows 11 실기기 실행 화면 (`v0.2.0`)

![gemini-dock Windows 11 실기기 화면](docs/assets/preview_desktop.png)

> Windows 11 실기기에서 네이티브 `gemini-dock-windows-x86_64.exe`를 직접 실행해 캡처한 화면입니다.

---

## 주요 기능 (`v0.2.0`)

- **PC 데스크톱 워크스페이스 + 1클릭 우측 도킹**: 넉넉한 `1040×740` PC 창으로 시작하며, 상단 `도킹` 버튼으로 `480px` 우측 사이드바 전환 및 `초슬림(Borderless)` · `Alt+Space` 슬라이드 토글을 지원합니다.
- **다크 / 라이트 2모드**: 저채도 차콜 다크(`#111318`)와 스튜디오 라이트(`#FAFAFA` · `#FFFFFF`)를 상단 `☀ / 🌙` 버튼으로 즉시 전환합니다.
- **46px 아이콘 레일 + 우측 분할 작업 패널**: 좌측 아이콘 레일(`채팅 · 병렬 스웜 · 스킬 · 플러그인`)과 우측 접이식 패널(`Diff` + 1클릭 `되돌리기`, 샌드박스 `터미널`, `VS Code / MCP / 로컬 OpenAI` 플러그인 연동)로 대화와 작업을 명확히 분리했습니다.
- **컴팩트 PC 입력 캡슐**: `+` 파일/이미지/영상 첨부, `/스킬` 선택, `Gemini 2.5 Pro / 2.5 Flash / 2.0 Flash / Local OpenAI API` 모델 드롭다운, `🎤` 음성 입력, `↑` 보내기, 파일명 테두리 없는 둥근 이미지 썸네일을 제공합니다.
- **초경량 네이티브 Rust**: Electron 없이 `eframe`/`egui` 이벤트 기반 렌더링으로 유휴 GPU 0%, 텔레메트리 0줄을 유지합니다.

---

## 빠른 시작 (5줄 이내)

### 방법 1: 비개발자용 `.exe` 원클릭 다운로드 (Rust 설치 불필요)
1. [GitHub Releases](https://github.com/ihwiyun/gemini-dock/releases/latest)에서 **`gemini-dock-windows-x86_64.exe`** 를 내려받습니다.
2. 공식 Gemini CLI가 없다면 터미널에 `npm install -g @google/gemini-cli`를 입력한 뒤 `gemini`로 한 번 로그인합니다.
3. `gemini-dock-windows-x86_64.exe`를 더블클릭하고, 언제든 **`Alt + Space`** 로 창을 열고 닫으세요.

### 방법 2: 소스에서 직접 빌드
```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
cargo build --release
./target/release/gemini-dock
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
