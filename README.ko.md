<div align="center">

# gemini-dock

**Windows · Linux용 초경량 순수 Rust AI 데스크톱 사이드바**  
무거운 웹 브라우저 엔진 없이 단일 파일 하나로 가볍게 실행되며, 구글 공식 Gemini CLI · Antigravity CLI · 로컬 AI 서버를 모두 지원합니다.

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

[![CI](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Zero Telemetry](https://img.shields.io/badge/Telemetry-Zero-2ea44f.svg)](#개인정보-보호-및-구글-약관-준수)

</div>

---

## 한눈에 보는 실행 화면

<div align="center">
  <img src="docs/screenshots/demo.gif" alt="gemini-dock 실행 데모" width="880" />
</div>

<details>
<summary>한국어 전체 화면 보기</summary>

![gemini-dock 한국어 화면](docs/screenshots/preview-ko.png)

</details>

---

## 왜 `gemini-dock`인가요?

대부분의 AI 데스크톱 앱은 채팅창 하나를 띄우기 위해 웹 브라우저 전체를 통째로 내장해 메모리를 수 GB씩 차지합니다. **`gemini-dock`**은 순수 Rust로 만든 가벼운 단일 실행 파일로, 누르자마자 켜지고 화면 옆에 깔끔하게 붙여 쓸 수 있습니다.

- **가볍고 빠른 단일 실행 파일**: Electron이나 무거운 브라우저 엔진 없이 바로 실행됩니다.
- **3종 AI 백엔드 & 한도 자동 전환**: **Gemini CLI (`gemini`)**, **Antigravity CLI (`agy`)**, **로컬 OpenAI 호환 서버**(Ollama, llama.cpp 등)를 클릭 한 번으로 전환할 수 있으며, 사용량 제한이나 시간 초과가 발생하면 다음 백엔드로 자동 전환합니다.
- **편리한 `@` · `/` 입력창과 이미지 붙여넣기**: `@`로 프로젝트 파일·`SKILL.md`·클립보드·`git diff`를 바로 첨부하고, `/`로 빠른 명령을 실행합니다. `Ctrl+V`로 스크린샷을 바로 붙여넣거나 파일을 끌어다 놓을 수 있습니다.
- **안전한 코드 작업**: API 키나 토큰이 메시지에 섞여 있으면 전송 전에 자동으로 알려 주고 클릭 한 번으로 가려 줍니다. 파일 수정 시 변경 이유와 Diff 미리보기, **1클릭 되돌리기**를 제공합니다.
- **대화 영구 저장 & 즉시 검색 (`Ctrl+K`)**: 모든 대화가 내 PC에 자동 저장되며, 과거 대화와 프로젝트 코드를 순식간에 함께 검색할 수 있습니다.
- **작업과 게임을 방해하지 않는 배려**: 백그라운드 명령이 창 포커스를 뺏지 않으며, 전체화면 게임이나 영상을 켤 때는 '항상 위 고정'을 자동으로 양보합니다.
- **5개국어 자동 지원**: OS 언어에 맞춰 **한국어, English, 日本語, 简体中文, Español**로 자동 실행되며 `/lang`으로 언제든 바꿀 수 있습니다.

---

## 시작하기 (3단계)

### 일반 사용자용 (설치 과정 없음)
1. **다운로드**: [최신 릴리스 페이지](https://github.com/ihwiyun/gemini-dock/releases/latest)에서 **`gemini-dock-windows-x86_64.exe`** (또는 Linux 파일)를 내려받습니다.
2. **AI 연결**:
   - **구글 Gemini 사용 시(추천)**: 터미널에서 구글 공식 CLI를 한 번만 설치하고 로그인하세요.
     ```bash
     npm install -g @google/gemini-cli
     gemini
     ```
   - **로컬 AI 사용 시**: 앱 좌측 하단 설정(`*`)에서 로컬 서버 주소(예: `http://127.0.0.1:8080`)를 입력하면 됩니다.
3. **실행**: `gemini-dock-windows-x86_64.exe`를 더블클릭하고, 언제든 **`Alt + Space`** 로 열고 닫으세요.

### 개발자용 (소스에서 직접 빌드)
```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
cargo build --release --bin gemini-dock
```

---

## 자주 쓰는 단축키

| 단축키 | 설명 |
| :--- | :--- |
| **`Alt + Space`** | 어디서나 `gemini-dock` 열기 / 숨기기 *(설정에서 변경 가능)* |
| **`@`** | 프로젝트 파일, `SKILL.md` 스킬, `@clipboard`, `@git_diff` 자동완성 첨부 |
| **`/`** | 빠른 명령 실행: `/find`, `/undo`, `/model`, `/compact`, `/lang`, `/clear` |
| **`Ctrl + K`** | 과거 대화 기록과 현재 프로젝트 코드 통합 검색 |
| **`Ctrl + V`** | 클립보드 스크린샷 바로 첨부 |
| **`Ctrl + Shift + E`** | 에러 1초 스냅 (클립보드 오류 로그 + 현재 `git diff` 자동 묶음 첨부) |
| **`Esc`** | 실행 중인 작업 즉시 중단 |

---

## 개인정보 보호 및 구글 약관 준수

- **100% 로컬 저장 & 텔레메트리 없음**: 사용 기록을 외부로 수집·전송하지 않으며 모든 대화는 내 PC에만 저장됩니다.
- **공식 CLI만 사용 (2026년 12월 7일 기준 검토)**: 비공식 OAuth 토큰 추출, 비공개 API 분석, IDE 후킹 코드는 **단 1줄도 포함하지 않습니다.** 구글 공식 오픈소스 [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli) / `agy` 실행 또는 사용자 본인의 로컬 AI 서버 연결만 지원합니다.
  > *유의사항: 본 프로젝트는 2026년 12월 7일 기준 구글 서비스 약관을 준수하도록 설계되었으나, 외부 정책은 예고 없이 변경될 수 있으므로 향후에도 절대적인 준수를 보장하지는 않습니다. 최신 약관 준수 여부는 사용자가 직접 확인해야 합니다.*

---

## 라이선스

**GNU General Public License v3.0 (GPL-3.0)** — [LICENSE](LICENSE) 참조.

<div align="center">

### ⭐ 가볍고 깔끔한 도구가 마음에 드셨다면 Star를 눌러 주세요!

</div>
