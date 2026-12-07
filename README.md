<div align="center">

# gemini-dock

**Ultra-lightweight native Rust AI sidebar docked to your desktop — powered by official `@google/gemini-cli` or any local OpenAI-compatible server.**

[English](README.md) · [한국어](README.ko.md)

[![CI Build](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Google ToS](https://img.shields.io/badge/Google%20ToS-Reviewed%202026--12--07-2ea44f.svg)](#google-tos-compliance--prompt-injection-guard)

</div>

---

## Visual Preview

> Capture your own 15–20s demo and screenshots by following [docs/DEMO_GUIDE.md](docs/DEMO_GUIDE.md).

![gemini-dock Demo](docs/assets/demo.gif)

| Right-Edge Sidebar | Drag & Drop Context | Parallel Swarm (4 Workers) |
| :---: | :---: | :---: |
| ![Sidebar](docs/assets/sidebar.png) | ![Drag and Drop](docs/assets/drag_drop.png) | ![Swarm](docs/assets/swarm.png) |

---

## Why `gemini-dock`?

Electron-based AI IDEs and desktop wrappers routinely consume gigabytes of RAM and keep GPU compositors awake even while idle. `gemini-dock` is built in native Rust (`eframe`/`egui`) with strict event-driven rendering.

| Metric | Electron AI IDEs / Wrappers | `gemini-dock` (Native Rust) |
| :--- | :--- | :--- |
| **Idle RAM** | 1.5 – 4.0 GB | **~20 – 40 MB** |
| **Idle GPU / CPU** | Continuous compositor activity | **0% idle** (event-driven repaint + 2s metrics tick) |
| **Process Isolation** | Unbounded child shells | **OS Job Object (Windows) / `setpgid` + `rlimit` (Linux)** with `<1 ms` tree kill |
| **Parallelism** | Single chat thread | **Up to 4 parallel swarm workers** with per-file write locks |
| **Telemetry** | Often enabled by default | **0 lines of telemetry** — 100% local disk & OS keychain |
| **License** | Proprietary / Mixed | **GPL-3.0** (Copyleft open source) |

---

## Quick Start (< 5 Lines)

### Option 1: Prebuilt Binary (No Rust Required)
1. Download the latest `gemini-dock-windows-x86_64.exe` (or Linux `x86_64`) from [GitHub Releases](https://github.com/ihwiyun/gemini-dock/releases/latest).
2. Install the official Google CLI (if not installed): `npm install -g @google/gemini-cli` and sign in once with `gemini`.
3. Double-click `gemini-dock.exe` and press **`Alt + Space`** anytime to slide the sidebar in or out.

### Option 2: Build from Source
```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
cargo build --release
./target/release/gemini-dock
```

### Supported Platforms (Honest Verification Status)
- **Windows 11 (`x86_64`)**: Real-device verified (native Win32 `SPI_GETWORKAREA`, `SetWindowPos`, Job Object sandbox, Korean font `malgun.ttf`).
- **Linux (`x86_64`)**: Compiled and unit-tested continuously on GitHub Actions CI (`ubuntu-latest`) with `setpgid` + `RLIMIT_AS`/`RLIMIT_CPU` isolation; real-device GUI feedback is warmly welcomed via Issues!

---

## Core Architecture (4 Rust Crates)

- `crates/dock-platform`: OS sandbox (`PlatformSandbox`), right-edge sidebar docking (`SidebarWindowOps`), `Alt+Space` global hotkey, lightweight 2s RAM/GPU metrics (zero WMI).
- `crates/dock-backend`: `GeminiCliBackend` (official `@google/gemini-cli` subprocess + token-bucket rate limiter + exponential backoff), `OpenAiCompatBackend` (SSE streaming for local models like `Rust_NoHalf`, llama.cpp, Ollama with optional API key), and **80% automatic context compaction** (summarizes old tool outputs while preserving `TODO`/`plan` blocks).
- `crates/dock-core`: 5 workspace tools (`read_file`, `write_patch` with Unified Diff, `.gitignore`-aware `list_dir`/`grep_search`, `run_shell`, `git_checkpoint` with 1-click Undo), `AttachmentManager` (drag-and-drop code/image classification), `SkillLoader` (`SKILL.md` YAML frontmatter + `/skill` autocomplete), `SwarmManager` (up to 4 concurrent workers + per-file mutex), and `SecurityGuard`.
- `crates/dock-ui`: Ultra-lightweight `eframe`/`egui` sidebar UI with Korean font auto-detection (`malgun.ttf` / Noto Sans CJK).

---

## Google ToS Compliance & Prompt Injection Guard

- **Designed for Google Terms of Service Compliance (Reviewed Dec 7, 2026)**: `gemini-dock` contains **zero lines** of unofficial OAuth token extraction, private API reverse engineering, or IDE client hooking. It solely executes the official open-source [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli) (Apache-2.0) CLI or connects to your own local OpenAI-compatible server.
  > **Disclaimer**: While this project was built to align with Google's Terms of Service as of **December 7, 2026**, third-party policies may change over time. Absolute or perpetual compliance cannot be guaranteed, and users remain responsible for ensuring their usage complies with the latest applicable terms.
- **Zero Telemetry**: No analytics, crash reporting, or external logging.
- **Defense-in-Depth Prompt Injection Guard**:

```text
[File / Shell Output]
        │
        ▼  canonicalize() path confinement (blocks ../ & outside-root escape)
        ▼  <untrusted_data source="...">...</untrusted_data> physical boundary + tag-breakout escaping
        ▼  Taint tracking: shell/network commands after reading untrusted data OR destructive commands
           (rm -rf, del /s, format, reg, curl|sh, Invoke-Expression, system paths)
        │
        ▼
[UI Approval Card: Allow / Deny]  ──▶  OS Sandbox (Win32 Job Object / Linux setpgid + rlimit)
```

---

## License

Licensed under the **GNU General Public License v3.0** — see [LICENSE](LICENSE) for the full text. Attribution and source disclosure are required for modified redistributions.

---

<div align="center">

### ⭐ If `gemini-dock` saved your RAM, please give it a Star!

Stars help more developers discover a native, zero-telemetry Rust alternative to heavy Electron AI wrappers.

</div>
