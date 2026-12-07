<div align="center">

# gemini-dock

**Ultra-lightweight native Rust AI desktop workstation & right-edge dock — Dark/Light modes, Diff/Terminal/Plugins split inspector, official `@google/gemini-cli` & local OpenAI API.**

**[English](README.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [Español](README.es.md)**

[![CI Build](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Google ToS](https://img.shields.io/badge/Google%20ToS-Reviewed%202026--12--07-2ea44f.svg)](#google-tos-compliance--prompt-injection-guard)

</div>

---

## Real Windows 11 Desktop Preview (`v0.2.0`)

![gemini-dock Windows 11 Desktop Preview](docs/assets/preview_desktop.png)

> Captured directly from the native `gemini-dock-windows-x86_64.exe` binary on Windows 11.

---

## Key Features (`v0.2.0`)

- **PC Workstation + 1-Click Right-Edge Dock**: Launches as a spacious `1040×740` desktop workspace and toggles into a `480px` right-edge docked sidebar (plus 1-click borderless mode & `Alt+Space` global slide hotkey).
- **Dark & Light Modes**: Low-chroma Charcoal Dark (`#111318`) and Studio Editorial Light (`#FAFAFA` / `#FFFFFF`) with instant `☀ / 🌙` switching.
- **46px Icon Rail + Split Inspector**: Dedicated left rail (`Chat`, `Swarm`, `Skills`, `Plugins`) and collapsible right-hand workspace inspector (`Diff` with 1-click `Undo`, sandboxed `Terminal`, and local `Plugins / App Connectors` for VS Code, Browser/MCP, and Local OpenAI servers).
- **Rich Chat & Media Composer**: Compact PC-scale controls (`+` native file picker, `/Skill` YAML loader, `Gemini 2.5 Pro / 2.5 Flash / 2.0 Flash / Local OpenAI API` model selector, `🎤` voice input, `↑` send), borderless rounded image thumbnails, and media playback.
- **Ultra-Lightweight Native Rust**: Event-driven `eframe`/`egui` rendering (no Electron, 0% idle GPU, 0 telemetry).

---

## Why `gemini-dock`?

| Metric | Electron AI IDEs / Wrappers | `gemini-dock` (Native Rust) |
| :--- | :--- | :--- |
| **Idle RAM** | 1.5 – 4.0 GB | **~158 MB** (measured Windows 11 WorkingSet incl. OpenGL & CJK font) |
| **Idle GPU / CPU** | Continuous compositor activity | **0% idle** (event-driven repaint) |
| **Workspace UI** | Heavy chrome | **Dark / Light 2 modes · 46px rail · Split Diff/Terminal/Plugins** |
| **Process Isolation** | Unbounded child shells | **Win32 Job Object / Linux `setpgid` + `rlimit`** (`<1 ms` tree kill) |
| **Parallelism** | Single chat thread | **Up to 4 parallel swarm workers** with per-file write locks |
| **Telemetry** | Often enabled by default | **0 lines of telemetry** — 100% local |
| **License** | Proprietary / Mixed | **GPL-3.0** |

---

## Quick Start (< 5 Lines)

### Option 1: 1-Click Prebuilt `.exe` (No Rust Required)
1. Download **`gemini-dock-windows-x86_64.exe`** (or Linux `x86_64`) from [GitHub Releases](https://github.com/ihwiyun/gemini-dock/releases/latest).
2. Install Google's official CLI (if not installed): `npm install -g @google/gemini-cli` and sign in once with `gemini`.
3. Double-click `gemini-dock-windows-x86_64.exe` and press **`Alt + Space`** anytime to toggle visibility.

### Option 2: Build from Source
```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
cargo build --release
./target/release/gemini-dock
```

---

## Google ToS Compliance & Prompt Injection Guard

- **Designed for Google Terms of Service Compliance (Reviewed Dec 7, 2026)**: `gemini-dock` contains **zero lines** of unofficial OAuth token extraction, private API reverse engineering, or IDE client hooking. It solely executes the official open-source [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli) (Apache-2.0) CLI or connects to your own local OpenAI-compatible server.
  > **Disclaimer**: While this project was designed to comply with Google's Terms of Service as of **December 7, 2026**, third-party policies may change without notice. Absolute or perpetual compliance cannot be guaranteed, and users remain responsible for verifying compliance with the latest applicable terms.
- **Defense-in-Depth Prompt Injection Guard**: `canonicalize()` path confinement, `<untrusted_data>` boundary tagging, and mandatory **UI Approval Cards (`Allow / Deny`)** for destructive or post-untrusted shell commands.

---

## License

Licensed under the **GNU General Public License v3.0** — see [LICENSE](LICENSE).

<div align="center">

### ⭐ If `gemini-dock` saved your RAM, please give it a Star!

</div>
