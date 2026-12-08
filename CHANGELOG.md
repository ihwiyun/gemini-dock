# Changelog

All notable changes to `gemini-dock` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-08

Debut release of **`gemini-dock`** — an editor-agnostic, pure-Rust native AI sidebar for Windows and Linux (~11 MB single portable executable, zero Electron overhead, zero telemetry).

### Highlights
- **Dual Theme (Dark & Light)**: Calm matte dark and crisp high-contrast light palettes with 1-click switching and local persistence.
- **2-Column Settings Dialog & Responsive Sidebar Layout**: Clean 2-column Settings dialog (Language, Light/Dark theme, Shortcuts, Workspace & multi-drive Allowed Folders, and Account & Backends), streamlined titlebar, synced live backend/model pill, collapsible Inspector, overlay sheets (Search, Skills & MCP, History), and overflow-safe compact docked sidebar ergonomics.
- **Pure-Rust Markdown & Syntax-Tinted Code Cards**: Native Markdown rendering (headings, lists, blockquotes, inline code, links) with recessed syntax-highlighted code blocks, horizontal scrolling in compact mode, and 1-click **Copy** (`Copied` feedback).
- **1-Click Structured Handoff (`Copy Handoff`)**: Copy any reply or diff as a clean, self-contained Markdown handoff snippet ready for Antigravity, Claude Code, Cursor, or GitHub PRs.
- **Built-In Slash Workflows & Context Shortcuts**: Native session-driven `/swarm` (dynamically splits complex tasks into right-sized parallel subtasks instead of rigid fixed slots), `/boost` (multi-stage deep-thinking mode), `/plan` (structured step-by-step planning), `/grill-me` (interactive design interview), `/review` (auto-attaches `@git_diff` for bug/security review), `/fix` (auto-captures error + diff for root-cause diagnosis), `/compact` (context compaction), and `@recent_errors`.
- **Silent In-App CLI Install, Optional `GEMINI_API_KEY` & 3-Backend Auto-Fallback**: 100% TOS-safe guided setup with automatic Windows/Linux CLI discovery (no manual PATH hunting), silent in-app installation of Google's official `gemini` CLI, official OAuth sign-in or optional locally stored `GEMINI_API_KEY` (passed solely via environment variable), live **Test Connection** for Gemini CLI / Antigravity CLI (`agy`) / local OpenAI-compatible AI (Ollama, LM Studio, llama.cpp), and automatic rate-limit fallback (`Gemini Pro` → `Flash` → `agy` → Local AI).
- **Native Folder Picker, Multi-Drive Allowed Folders & Project Rule Auto-Discovery**: Pick workspaces and additional Allowed Folders across drives using your OS native folder dialog, with automatic discovery of `AGENTS.md`, `GEMINI.md`, and `CLAUDE.md` project instructions alongside unified skills (`SKILL.md`) and read-only MCP configs from Gemini, Antigravity, Claude Code, and workspace roots.
- **Headless Companion CLI & Drop-In Agent Skills**: Supports `gemini-dock ask "<prompt>" [--model <id>] [--no-fallback]` (Secret Guard + automatic rate-limit fallback) and `gemini-dock search "<query>"` (local SQLite FTS5 history + workspace search), plus ready-to-use skills under `integrations/antigravity-skill/` and `integrations/claude-skill/`.
- **Opt-In Agent Auto-Edit Mode & Built-In Safety**: Safe Read/Suggest mode by default, plus a 1-click **Auto-Edit** toggle that lets official Gemini CLI edit local files directly with an automatic Git checkpoint, refreshed visual Diff Inspector, and **1-click Undo** — alongside Pre-send Secret Guard (scans and masks prompt text plus attachments), OS process sandboxing, and 100% local SQLite storage with zero telemetry.
- **Native Windows & Linux Ergonomics**: Global hotkey (`Alt + Space`) with live rebinding (Linux Wayland note: global hotkeys depend on compositor support), multi-monitor & high-DPI right-docking, CJK IME composition safety, `Ctrl + V` clipboard screenshot paste, `Ctrl + Shift + E` 1-second error + diff snap, non-blocking `Ctrl + K` search palette, and fullscreen auto-yield.
- **5 Built-In Languages & Lean CJK Fonts**: Full localization across **English, 한국어, 日本語, 简体中文, and Español** with locale-prioritized CJK font loading.
- **Original Pure-Rust Vector Iconography & Brand Assets**: Crisp geometric vector icons and original sidebar-dock brand mark (`docs/assets/logo.png`, `icon.png`, `icon.ico`).
- **1-Line Fail-Closed Installers, Desktop Shortcuts & Compliance**: `scripts/install.ps1` (Windows Start Menu & Desktop shortcuts, running-instance guard, fail-closed `SHA256SUMS.txt` check), `scripts/install.sh` (Linux `.desktop` entry, fail-closed `SHA256SUMS.txt` check), `NOTICE`, `SECURITY.md`, and GPL-3.0 licensing.
