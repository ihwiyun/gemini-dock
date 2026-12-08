# Changelog

All notable changes to `gemini-dock` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-08

Debut release of **`gemini-dock`** — an editor-agnostic, pure-Rust native AI sidebar for Windows and Linux (~11 MB single portable executable, zero Electron overhead, zero telemetry).

### Highlights
- **Dual Theme (Dark & Light)**: Calm matte dark and crisp high-contrast light palettes with 1-click switching and local persistence.
- **2-Column Settings Dialog, Folder-Grouped Sessions & Responsive Sidebar Layout**: Clean 2-column Settings dialog (Language, Light/Dark theme, configurable/toggleable Global Hotkey, Workspace & multi-drive Allowed Folders, and Account & Backends), folder-grouped sidebar sessions, streamlined titlebar, synced live backend/model pill, collapsible Inspector, and overflow-safe compact docked sidebar ergonomics.
- **3 Clear Connection Paths & Auto-Fallback**:
  - **Official Gemini API Key (`GEMINI_API_KEY`)**: Instant connection directly to Google's official Gemini API — zero terminal and zero Node.js required, with live connection verification.
  - **Free Google Account via Official Gemini CLI (`@google/gemini-cli`)**: Automatic Windows/Linux CLI discovery, silent in-app CLI install (requires Node.js / `npm`), and official Google OAuth sign-in, plus **Antigravity CLI (`agy`)** auto-detection.
  - **Local AI (Ollama / LM Studio / llama.cpp)**: 100% offline OpenAI-compatible local server support (zero Node.js required) with live connection testing and automatic rate-limit fallback.
- **Pure-Rust Markdown & Syntax-Tinted Code Cards**: Native Markdown rendering (headings, lists, blockquotes, inline code, links) with recessed syntax-highlighted code blocks, horizontal scrolling in compact mode, and 1-click **Copy** (`Copied` feedback).
- **1-Click Structured Handoff (`Copy Handoff`)**: Copy any reply or diff as a clean, self-contained Markdown handoff snippet ready for Antigravity, Claude Code, Cursor, or GitHub PRs.
- **7 Combinable Slash Workflows & Utility Commands**: Native session-driven workflows that can be stacked as chips — `/goal` (deep end-to-end goal execution), `/swarm` (dynamically splits complex tasks into right-sized parallel subtasks), `/boost` (multi-stage deep-thinking mode), `/plan` (structured step-by-step planning), `/grill-me` (interactive design interview), `/review` (auto-attaches `@git_diff` for bug/security review), and `/fix` (auto-captures error + diff for root-cause diagnosis) — alongside utility commands (`/compact`, `/find`, `/undo`, `/model`, `/lang`, `/clear`) and `@recent_errors`.
- **Tabbed Skills / Rules / Workflows Panel & Native Folder Picker**: Dedicated user folders (`~/.gemini-dock/skills`, `~/.gemini-dock/rules`) with 1-click **Open Folder** and starter templates, automatic discovery of workspace `AGENTS.md` / `GEMINI.md` / `CLAUDE.md` and existing Gemini / Antigravity / Claude Code `SKILL.md` files, plus OS native folder & file pickers and multi-drive Allowed Folders.
- **Tabbed Local Search (`Ctrl + K`)**: Dedicated **`Chats`**, **`File names`**, and **`File contents`** tabs backed by read-only local SQLite FTS5 and gitignore-aware workspace scanning.
- **Headless Companion CLI & Drop-In Agent Skills**: Supports `gemini-dock ask "<prompt>" [--model <id>] [--no-fallback]`, `gemini-dock search "<query>"`, and `--help` / `--version`, plus ready-to-use cross-platform companion skills under `integrations/antigravity-skill/` and `integrations/claude-skill/`.
- **Opt-In Agent Auto-Edit Mode & Built-In Safety**: Safe Read/Suggest mode by default, plus a 1-click **Auto-Edit** toggle that lets official Gemini CLI edit local files directly with an automatic Git checkpoint, refreshed visual Diff Inspector, and **1-click Undo** — alongside Pre-send Secret Guard (scans and 1-click masks both prompt text and flagged text file attachments), OS process sandboxing, and 100% local SQLite storage with zero telemetry.
- **Native Windows & Linux Ergonomics**: Default `Alt + Shift + Space` global hotkey (configurable and toggleable on/off in Settings; compositor-dependent on Linux Wayland), single-instance guard with focus handoff, multi-monitor & high-DPI right-docking, CJK IME composition safety, `Ctrl + V` clipboard screenshot paste, `Ctrl + Shift + E` 1-second error + diff snap, and fullscreen auto-yield.
- **5 Built-In Languages & Lean CJK Fonts**: Full localization across **English, 한국어, 日本語, 简体中文, and Español** with locale-prioritized CJK font loading.
- **Original Pure-Rust Vector Iconography & Brand Assets**: Crisp geometric vector icons and original sidebar-dock brand mark (`docs/assets/logo.png`, `icon.png`, `icon.ico`).
- **Hardened 1-Line Fail-Closed Installers & Compliance**: `scripts/install.ps1` (64-bit check, single-tag release resolution, pre-download lock check, same-volume staging, User PATH preservation, independent Start Menu & Desktop shortcuts, fail-closed `SHA256SUMS.txt` check), `scripts/install.sh` (single-tag release resolution, verified icon + binary, KDE & Freedesktop menu refresh, runtime library & display preflight, shell-aware PATH guidance, macOS source-build instructions), `NOTICE`, `SECURITY.md`, and **GPL-3.0-only** licensing.
