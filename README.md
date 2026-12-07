<div align="center">

# gemini-dock

**Lightweight Rust + Tauri v2 AI desktop workstation — Frameless `#0B0E14` dark UI, 4-Worker Swarm, 80% auto-compaction CTX gauge, official `@google/gemini-cli` & local OpenAI API.**

**[English](README.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [Español](README.es.md)**

[![CI Build](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Google ToS](https://img.shields.io/badge/Google%20ToS-Reviewed%202026--12--07-2ea44f.svg)](#google-tos-compliance--prompt-injection-guard)

</div>

---

## Real Windows 11 Desktop Preview (`v0.4.1`)

![gemini-dock Windows 11 Desktop Preview](docs/assets/preview_desktop.png)

> Captured directly from the `v0.4.1` `gemini-dock-windows-x86_64.exe` (`7.37 MB`) binary on Windows 11 — custom 38px frameless `#0B0E14` titlebar, 100% opaque dark canvas, and zero native white titlebar.

---

## Key Features (`v0.4.1`)

- **Tauri v2 + React + Tailwind CSS (Zero Native White Titlebar)**: Fully frameless (`decorations: false`, `transparent: false`) `#0B0E14` dark workstation with an integrated 38px drag-region titlebar (`status dot · gemini-dock · CTX % / 80% auto-compaction gauge · right panel toggle · window controls`).
- **52px Slim Rail + Collapsible Right Inspector**: Dedicated left rail (`New Chat`, `4-Worker Swarm` with live count badge, `SKILL.md` loader, `File Change History` with 1-click `Undo`, and `Settings`) while keeping the right `Diff / Terminal` inspector collapsed by default until toggled.
- **Clean Welcome & Drag-and-Drop Composer**: Focused welcome canvas with 3 quick-start cards (`Code Review`, `Bug Fix`, `Folder Analysis`) and a bottom `#161B26` composer (`+` file/image attach, model selector chip, `[Single | 4-Worker Swarm]` switch, and `#3B82F6` send button).
- **Reusable Native Rust Core (`dock-core`, `dock-backend`, `dock-platform`)**: Process isolation via Win32 Job Objects / Linux `setpgid` + `rlimit`, per-file write locks, checkpoint rollback, and `SKILL.md` YAML loading wired directly to Tauri Commands.

---

## Why `gemini-dock`?

| Metric | Electron AI IDEs / Wrappers | `gemini-dock` (Rust + Tauri v2) |
| :--- | :--- | :--- |
| **Binary Size** | 120 – 350 MB installer | **7.37 MB** single Windows `.exe` |
| **Main Process RAM** | 1.5 – 4.0 GB | **~26.7 MB** main Rust process (uses OS WebView2, no bundled Chromium) |
| **Window Chrome** | Heavy native chrome | **Custom 38px frameless `#0B0E14` titlebar · 52px slim rail** |
| **Process Isolation** | Unbounded child shells | **Win32 Job Object / Linux `setpgid` + `rlimit`** (`<1 ms` tree kill) |
| **Parallelism** | Single chat thread | **Up to 4 parallel swarm workers** with per-file write locks |
| **Telemetry** | Often enabled by default | **0 lines of telemetry** — 100% local |
| **License** | Proprietary / Mixed | **GPL-3.0** |

---

## Quick Start (< 5 Lines)

### Option 1: 1-Click Prebuilt `.exe` (No Rust Required)
1. Download **`gemini-dock-windows-x86_64.exe`** (or Linux `x86_64`) from [GitHub Releases](https://github.com/ihwiyun/gemini-dock/releases/latest).
2. Install Google's official CLI (if not installed): `npm install -g @google/gemini-cli` and sign in once with `gemini`.
3. Double-click `gemini-dock-windows-x86_64.exe` to launch immediately.

### Option 2: Build from Source
```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
npm --prefix crates/dock-ui/frontend install && npm --prefix crates/dock-ui/frontend run build
cargo build --release --bin gemini-dock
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
