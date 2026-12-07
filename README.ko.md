<div align="center">

# gemini-dock

**모니터 우측에 초경량으로 도킹되는 네이티브 Rust AI 사이드바 — 구글 공식 `@google/gemini-cli` 및 로컬 OpenAI 호환 API 지원**

[English](README.md) · [한국어](README.ko.md)

[![CI Build](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Google ToS](https://img.shields.io/badge/Google%20ToS-Reviewed%202026--12--07-2ea44f.svg)](#구글-약관-준수-및-프롬프트-인젝션-방어)

</div>

---

## 데모 미리보기

> 15~20초 데모 GIF 및 스크린샷 촬영 방법은 초보자용 [docs/DEMO_GUIDE.md](docs/DEMO_GUIDE.md)를 참고하세요.

![gemini-dock Demo](docs/assets/demo.gif)

| 우측 도킹 사이드바 | 드래그 앤 드랍 컨텍스트 | 병렬 스웜 (최대 4워커) |
| :---: | :---: | :---: |
| ![Sidebar](docs/assets/sidebar.png) | ![Drag and Drop](docs/assets/drag_drop.png) | ![Swarm](docs/assets/swarm.png) |

---

## 왜 `gemini-dock`인가요?

Electron 기반 AI IDE 및 데스크톱 클라이언트는 유휴 상태에서도 1.5~4 GB의 RAM과 GPU 컴포지터를 상시 점유합니다. `gemini-dock`은 순수 네이티브 Rust(`eframe`/`egui`)와 이벤트 기반 렌더링으로 설계되었습니다.

| 항목 | Electron 기반 IDE / 클라이언트 | `gemini-dock` (네이티브 Rust) |
| :--- | :--- | :--- |
| **유휴 RAM 점유율** | 1.5 ~ 4.0 GB | **~20 ~ 40 MB** |
| **유휴 GPU / CPU** | GPU 컴포지터 상시 사용 | **유휴 0%** (이벤트 기반 갱신 + 2초 상태바 타이머) |
| **자식 프로세스 격리** | 프로세스 트리 누수 위험 | **Windows Job Object / Linux `setpgid` + `rlimit`** (중단 시 1ms 일괄 회수) |
| **병렬 작업** | 단일 대화 스레드 | **최대 4개 병렬 스웜 워커** + 파일별 동시 쓰기 잠금 |
| **텔레메트리** | 기본 수집 포함 사례 다수 | **0줄** — 모든 설정·대화·스킬 로컬 저장 |
| **라이선스** | 상용 / 혼합 | **GPL-3.0** (출처 표기 및 수정·재배포 시 소스 공개 의무) |

---

## 빠른 시작 (5줄 이내)

### 방법 1: 비개발자용 실행 파일(`.exe`) 바로 실행
1. [GitHub Releases](https://github.com/ihwiyun/gemini-dock/releases/latest)에서 `gemini-dock-windows-x86_64.exe`를 내려받습니다.
2. 공식 Gemini CLI가 없다면 터미널에 `npm install -g @google/gemini-cli`를 입력한 뒤 `gemini`로 한 번 로그인합니다.
3. `gemini-dock.exe`를 더블클릭하고, 언제든 **`Alt + Space`** 로 사이드바를 열고 닫으세요.

### 방법 2: 소스에서 직접 빌드
```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
cargo build --release
./target/release/gemini-dock
```

### 지원 OS 및 검증 범위 (정직한 표기)
- **Windows 11 (`x86_64`)**: 실기기 검증 완료 (Win32 `SPI_GETWORKAREA`, `SetWindowPos`, Job Object, 맑은 고딕 한글 폰트 자동 로드).
- **Linux (`x86_64`)**: GitHub Actions CI(`ubuntu-latest`) 컴파일 및 단위 테스트 통과 (`setpgid` + `RLIMIT_AS`/`RLIMIT_CPU` 격리). 리눅스 GUI 실기기 피드백을 환영합니다!

---

## 구글 약관 준수 및 프롬프트 인젝션 방어

- **구글 약관 준수 설계 (2026년 12월 7일 기준 검토)**: 비공식 OAuth 토큰 추출, 비공개 API 리버스 엔지니어링, Antigravity/IDE 후킹 코드는 **단 1줄도 포함하지 않습니다.** 오직 구글 공식 오픈소스 [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli)(Apache-2.0) 프로세스 실행 또는 사용자가 직접 띄운 로컬 OpenAI 호환 서버(`/v1/chat/completions`, 예: `Rust_NoHalf`) 연결만 지원합니다.
  > **유의사항**: 본 프로젝트는 **2026년 12월 7일 기준** 구글 서비스 약관 및 정책을 준수하도록 설계되었으나, 외부 정책은 예고 없이 변경될 수 있으므로 향후에도 완벽하고 절대적인 약관 준수를 보장하지는 않습니다. 사용자는 최신 정책 준수 여부를 스스로 확인하고 사용할 책임이 있습니다.
- **프라이버시/텔레메트리 0줄**: 외부 서버로 분석 데이터나 로그를 전송하지 않습니다.
- **프롬프트 인젝션 및 위험 명령 다층 방어**:

```text
[파일 읽기 / 셸 출력 등 외부 데이터]
        │
        ▼  canonicalize() 경로 검증 (../ 및 워크스페이스 루트 탈출 차단)
        ▼  <untrusted_data source="...">...</untrusted_data> 물리적 경계 태그 + 탈출 이스케이프
        ▼  위험 명령(rm -rf, del /s, format, reg, curl|sh, Invoke-Expression, 시스템 경로)
           및 비신뢰 데이터 직후 셸/네트워크 명령 자동 실행 차단
        │
        ▼
[UI 승인 카드: 허용 / 거부]  ──▶  OS 샌드박스 (Win32 Job Object / Linux setpgid + rlimit)
```

---

## 라이선스

**GNU General Public License v3.0 (GPL-3.0)** — 전문은 [LICENSE](LICENSE)를 확인하세요.

---

<div align="center">

### ⭐ `gemini-dock`이 작업 환경의 RAM을 아껴 주었다면 Star를 눌러 주세요!

여러분의 Star는 가볍고 투명한 네이티브 Rust 오픈소스 도구를 더 많은 개발자에게 알리는 힘이 됩니다.

</div>
