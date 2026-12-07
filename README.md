<div align="center">

# gemini-dock

**A fast, lightweight desktop AI sidebar for Windows & Linux — built in pure Rust.**  
One tiny executable. No heavy browser engine. Works with Google's official Gemini CLI, Antigravity CLI, or your own local AI server.

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

[![CI](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml/badge.svg)](https://github.com/ihwiyun/gemini-dock/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ihwiyun/gemini-dock?display_name=tag)](https://github.com/ihwiyun/gemini-dock/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Zero Telemetry](https://img.shields.io/badge/Telemetry-Zero-2ea44f.svg)](#privacy--google-terms-compliance)

</div>

---

## See It in Action

<div align="center">
  <img src="docs/screenshots/demo.gif" alt="gemini-dock demo" width="880" />
</div>

<details>
<summary>View full English workspace screenshot</summary>

![gemini-dock English workspace](docs/screenshots/preview-en.png)

</details>

---

## What Makes `gemini-dock` Different?

Most AI desktop apps bundle an entire web browser just to show a chat window, eating gigabytes of RAM. **`gemini-dock`** is written in pure native Rust as a single lightweight file that opens instantly, docks neatly to the side of your screen, and stays out of your way.

- **Instant & Lightweight**: Single executable with no Electron or Chromium overhead.
- **3 Backends, Automatic Fallback**: Switch between **Gemini CLI (`gemini`)**, **Antigravity CLI (`agy`)**, and any **local OpenAI-compatible AI** (Ollama, llama.cpp, etc.) in one click. If one hits a rate limit or timeout, `gemini-dock` can automatically fall back to the next.
- **Smart `@` & `/` Input**: Type `@` to attach project files, `SKILL.md` workflows, clipboard text, or `git diff`; type `/` for quick commands. Paste screenshots directly with `Ctrl+V` or drag-and-drop files.
- **Built-in Safety**: Automatically scans outgoing messages for accidentally pasted API keys or tokens and masks them in one click. File edits include a clear 1-line summary, visual Diff preview, and **1-click Undo**.
- **Never Lose a Chat (`Ctrl+K`)**: Every conversation is saved locally in an embedded database and searchable alongside your project code in milliseconds.
- **Work & Game Friendly**: Background commands never steal window focus, and "Always on top" automatically steps aside when you launch a fullscreen game or video.
- **5 Languages Out of the Box**: Automatically matches your OS language (**English, 한국어, 日本語, 简体中文, Español**) and switches anytime via `/lang`.

---

## Getting Started (3 Easy Steps)

### For Everyone (No Coding Needed)
1. **Download**: Grab **`gemini-dock-windows-x86_64.exe`** (or Linux binary) from the [Latest Release](https://github.com/ihwiyun/gemini-dock/releases/latest).
2. **Connect an AI Backend**:
   - **Google Gemini (Recommended)**: Install Google's official CLI once:
     ```bash
     npm install -g @google/gemini-cli
     gemini
     ```
   - **Or Local AI**: Open Settings (`*` in the bottom-left corner) and enter your local server URL (e.g. `http://127.0.0.1:8080`).
3. **Launch**: Double-click `gemini-dock-windows-x86_64.exe` and press **`Alt + Space`** anytime to show or hide it.

### Build from Source (Developers)
```bash
git clone https://github.com/ihwiyun/gemini-dock.git
cd gemini-dock
cargo build --release --bin gemini-dock
```

---

## Handy Shortcuts

| Shortcut | What It Does |
| :--- | :--- |
| **`Alt + Space`** | Show or hide `gemini-dock` from anywhere *(customizable in Settings)* |
| **`@`** | Attach workspace files, `SKILL.md` skills, `@clipboard`, or `@git_diff` |
| **`/`** | Quick commands: `/find`, `/undo`, `/model`, `/compact`, `/lang`, `/clear` |
| **`Ctrl + K`** | Search past conversations and local project files instantly |
| **`Ctrl + V`** | Paste a screenshot directly from your clipboard |
| **`Ctrl + Shift + E`** | 1-second Error Snap (attaches your clipboard error + current `git diff`) |
| **`Esc`** | Immediately stop a running task |

---

## Privacy & Google Terms Compliance

- **100% Local & Zero Telemetry**: `gemini-dock` never tracks usage, never phones home, and stores all chat history locally on your machine.
- **Official CLI Only (Reviewed Dec 7, 2026)**: `gemini-dock` contains **zero** unofficial OAuth token extraction, private API reverse engineering, or IDE hooking. It only runs the official open-source [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli) / `agy` CLI or connects to your own local AI server.
  > *Note: Designed to comply with Google's Terms of Service as of December 7, 2026. Because third-party policies can change without notice, perpetual compliance cannot be guaranteed and users are responsible for checking the latest terms.*

---

## License

Released under the **GNU General Public License v3.0 (GPL-3.0)** — see [LICENSE](LICENSE).

<div align="center">

### ⭐ If you like fast, clean tools, give `gemini-dock` a Star!

</div>
