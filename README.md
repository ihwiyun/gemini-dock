<div align="center">

# gemini-dock

**Ultra-lightweight Pure Rust (`egui 0.29`) AI desktop workstation & right-edge dock — Single `.exe`, frameless `#0B0E14` dark UI, 3-tier backends (`gemini` / `agy` / Local LLM), Pre-send Secret Guard, SQLite FTS5 search, and 5-language native UI.**

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

[![CI Build](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Pure Rust](https://img.shields.io/badge/Rust-Pure%20egui%200.29-orange.svg)](#why-gemini-dock)
[![Google ToS](https://img.shields.io/badge/Google%20ToS-Reviewed%202026--12--07-2ea44f.svg)](#google-tos-compliance--security)

</div>

---

## Live Demo (`v0.4.0`)

<div align="center">
  <img src="docs/screenshots/demo.gif" alt="gemini-dock v0.4.0 Interactive Demo" width="900" />
</div>

### English UI Preview (`preview-en.png`)
![gemini-dock English Preview](docs/screenshots/preview-en.png)

> Captured directly from `gemini-dock`'s native `egui 0.29` framebuffer (`--screenshot-lang en`, zero desktop/wallpaper exposure).

---

## Why `gemini-dock`?

| Feature / Metric | Electron / WebView AI Clients | `gemini-dock` v0.4.0 (Pure Rust) |
| :--- | :--- | :--- |
| **Runtime** | Bundled Chromium / WebView2 | **100% Pure Rust (`egui 0.29`) single binary** |
| **Frameless Dark UI** | Native white titlebar or heavy chrome | **34px custom `#0B0E14` bar + 6px 8-edge Windows resize fix** |
| **3-Tier Backends** | Single vendor lock-in | **`Gemini CLI (gemini)` · `Antigravity (agy)` · `Local OpenAI LLM`** |
| **Quota Resilience** | Fails on 429 / timeout | **Auto Quota Fallback (`Pro -> Flash -> agy -> Local`)** |
| **Secret Leak Guard** | None | **Pre-send Regex Guard (`AIza`/`ghp_`/`sk-`/`xoxb-`) + 1-Click Mask** |
| **Session & Code Search** | Slow / lost on crash | **Bundled SQLite FTS5 + `ignore` instant `Ctrl+K` search (<50ms)** |
| **Focus & Gaming Safety** | Console popups / stays over games | **`CREATE_NO_WINDOW` + Fullscreen Auto-Yield (`SHQueryUserNotificationState`)** |
| **Languages & CJK Fonts** | English-only or broken glyphs | **5-language i18n (`en`/`ko`/`ja`/`zh-CN`/`es`) + OS CJK font fallback** |
| **Telemetry & License** | Telemetry enabled / Proprietary | **0 lines of telemetry · GPL-3.0** |

---

## Keyboard Shortcuts & Commands

| Shortcut / Command | Action |
| :--- | :--- |
| **`Alt + Space`** *(customizable)* | Global toggle (avoid PowerToys conflict in Settings) |
| **`@`** | Autocomplete workspace files (`ignore`), `SKILL.md`, `@clipboard`, `@git_diff`, `@recent_errors` |
| **`/`** | Slash commands: `/find`, `/undo`, `/model`, `/compact`, `/lang`, `/clear` |
| **`Ctrl + K`** | Unified Search across past chats (SQLite FTS5) & local workspace code |
| **`Ctrl + V`** | Paste clipboard image as thumbnail chip + pass to multimodal backend |
| **`Ctrl + Shift + E`** | 1-Second Error Snap (bundles clipboard error log + `git diff --stat`) |
| **`Esc`** | 0.1s instant stop (`TerminateJobObject` / `killpg` process tree kill) |
| **`Enter` / `Shift+Enter`** | Send (or Mid-run Steer while running) / Newline |

---

## Quick Start

### Option 1: Single Prebuilt Executable (No Rust Required)
1. Download **`gemini-dock-windows-x86_64.exe`** (or Linux `x86_64`) from [GitHub Releases](https://github.com/ihwiyun/gemini-dock/releases/latest).
2. Install an official CLI backend if needed: `npm install -g @google/gemini-cli` (or use `agy` / any local OpenAI server at `http://127.0.0.1:8080`).
3. Double-click `gemini-dock-windows-x86_64.exe`.

### Option 2: Build from Source
```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
cargo build --release --bin gemini-dock
./target/release/gemini-dock
```

---

## Google ToS Compliance & Security

- **Google ToS Compliance (Reviewed Dec 7, 2026)**: Zero unofficial OAuth token extraction, zero private API reverse engineering, zero IDE hooking. Uses only official installed CLIs (`@google/gemini-cli`, `agy`) or user-configured local OpenAI-compatible endpoints.
  > **Disclaimer**: Designed to comply with Google's Terms of Service as of **December 7, 2026**. External policies may change without notice; perpetual compliance cannot be guaranteed and users remain responsible for verifying current terms.
- **Defense-in-Depth**: `canonicalize()` path confinement, `<untrusted_data>` boundary tagging, destructive command UI approval gate, Win32 Job Object / Linux `setpgid` + `rlimit` process isolation, and Pre-send Secret Guard.

---

## License

**GNU General Public License v3.0 (GPL-3.0)** — see [LICENSE](LICENSE).

<div align="center">

### ⭐ If `gemini-dock` boosted your workflow, please give it a Star!

</div>
