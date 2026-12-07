<div align="center">

![gemini-dock Banner](docs/assets/banner.svg)

# gemini-dock

**Ultra-lightweight thin-bezel native Rust AI sidebar — powered by official `@google/gemini-cli` or any local OpenAI-compatible server.**

**[English](README.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [Español](README.es.md)**

[![CI Build](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Google ToS](https://img.shields.io/badge/Google%20ToS-Reviewed%202026--12--07-2ea44f.svg)](#google-tos-compliance--prompt-injection-guard)

</div>

---

## Visual Preview

| Thin-Bezel Sidebar & Guard | Drag & Drop + `/SKILL.md` | Parallel Swarm (4 Workers) |
| :---: | :---: | :---: |
| ![Sidebar](docs/assets/sidebar.svg) | ![Drag and Drop](docs/assets/drag_drop.svg) | ![Swarm](docs/assets/swarm.svg) |

> Want to record your own live 15–20s GIF demo? See [docs/DEMO_GUIDE.md](docs/DEMO_GUIDE.md).

---

## Why `gemini-dock`?

Electron-based AI IDEs and desktop wrappers routinely consume gigabytes of RAM and keep GPU compositors awake even while idle. `gemini-dock` is built in native Rust (`eframe`/`egui`) with a thin-bezel dark UI (plus 1-click borderless mode) and strict event-driven rendering.

| Metric | Electron AI IDEs / Wrappers | `gemini-dock` (Native Rust) |
| :--- | :--- | :--- |
| **Idle RAM** | 1.5 – 4.0 GB | **~20 – 40 MB** |
| **Idle GPU / CPU** | Continuous compositor activity | **0% idle** (event-driven repaint + 2s metrics tick) |
| **Window Design** | Heavy title bars & chrome | **Thin-bezel dark theme** + 1-click borderless toggle |
| **Process Isolation** | Unbounded child shells | **Win32 Job Object / Linux `setpgid` + `rlimit`** (`<1 ms` tree kill) |
| **Parallelism** | Single chat thread | **Up to 4 parallel swarm workers** with per-file write locks |
| **Telemetry** | Often enabled by default | **0 lines of telemetry** — 100% local disk & OS keychain |
| **License** | Proprietary / Mixed | **GPL-3.0** (Copyleft open source) |

---

## Quick Start (< 5 Lines)

### Option 1: 1-Click Prebuilt `.exe` (No Rust Required)
1. Download **`gemini-dock-windows-x86_64.exe`** (or Linux `x86_64`) from [GitHub Releases](https://github.com/ihwiyun/gemini-dock/releases/latest).
2. Install Google's official CLI (if not installed): `npm install -g @google/gemini-cli` and sign in once with `gemini`.
3. Double-click `gemini-dock-windows-x86_64.exe` and press **`Alt + Space`** anytime to slide the sidebar in or out.

### Option 2: Build from Source
```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
cargo build --release
./target/release/gemini-dock
```

### Supported Platforms (Honest Verification Status)
- **Windows 11 (`x86_64`)**: Native Win32 `SPI_GETWORKAREA`, `SetWindowPos`, Job Object sandbox, Korean font `malgun.ttf`, GitHub Actions `windows-latest` CI & `.exe` release build.
- **Linux (`x86_64`)**: Continuously compiled and unit-tested on GitHub Actions CI (`ubuntu-latest`) with `setpgid` + `RLIMIT_AS`/`RLIMIT_CPU` isolation; real-device GUI feedback is warmly welcomed!

---

## Google ToS Compliance & Prompt Injection Guard

- **Designed for Google Terms of Service Compliance (Reviewed Dec 7, 2026)**: `gemini-dock` contains **zero lines** of unofficial OAuth token extraction, private API reverse engineering, or IDE client hooking. It solely executes the official open-source [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli) (Apache-2.0) CLI or connects to your own local OpenAI-compatible server.
  > **Disclaimer**: While this project was designed to comply with Google's Terms of Service as of **December 7, 2026**, third-party policies may change without notice. Absolute or perpetual compliance cannot be guaranteed, and users remain responsible for ensuring compliance with the latest applicable terms.
- **Zero Telemetry**: No analytics, crash reporting, or external logging.
- **Defense-in-Depth Prompt Injection Guard**:
  - `canonicalize()` path confinement blocks `../` and outside-root escapes.
  - External reads/shell outputs are wrapped in `<untrusted_data source="...">...</untrusted_data>` with closing-tag breakout escaping.
  - Destructive commands (`rm -rf`, `del /s`, `format`, `reg`, `curl | sh`, `Invoke-Expression`, system paths) and shell/network commands after reading untrusted data pause for an explicit **UI Approval Card (`Allow / Deny`)**.

---

## License

Licensed under the **GNU General Public License v3.0** — see [LICENSE](LICENSE).

<div align="center">

### ⭐ If `gemini-dock` saved your RAM, please give it a Star!

</div>
