# Changelog

All notable changes to `gemini-dock` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-12-08

### Added
- **Dual Theme (Dark & Light)**: Added 1-click Light/Dark theme switching with calm matte dark and crisp high-contrast light palettes, persisted locally.
- **Pure-Rust Markdown & Syntax-Tinted Code Cards**: Added native Markdown rendering (headings, lists, blockquotes, inline code, links) with recessed syntax-highlighted code cards, horizontal scrolling in compact mode, and 1-click **Copy** (`Copied` feedback).
- **1-Click Structured Handoff (`Copy Handoff`)**: Copy any reply or diff as a clean Markdown handoff snippet ready for Antigravity, Claude Code, Cursor, or GitHub PRs.
- **Unified Skills & MCP Auto-Bridge**: Automatically discovers skills (`SKILL.md`) and read-only MCP configs from Gemini, Antigravity, Claude Code, and workspace roots with source badges in both `@` and `/` autocomplete.
- **Headless Companion CLI & Drop-In Agent Skills**: Added `gemini-dock ask "<prompt>" [--model <id>] [--no-fallback]` (Secret Guard + automatic rate-limit fallback) and `gemini-dock search "<query>"` (local FTS5 history + workspace search), plus drop-in `SKILL.md` integrations under `integrations/antigravity-skill/` and `integrations/claude-skill/`.
- **Guided Official CLI Sign-In & Tabbed Settings**: Added 100% TOS-safe guided setup (official `gemini` CLI terminal login launcher, live **Test Connection** for Gemini CLI / Antigravity CLI / local OpenAI-compatible AI) and clean tabbed Settings (`General`, `Account & Backends`, `Shortcuts & Privacy`, `About & Legal`).
- **Original Pure-Rust Vector Iconography & Brand Emblem**: Replaced all placeholder text icons with crisp vector glyphs and an original sidebar-dock brand mark (`docs/assets/logo.png`, `icon.png`, `icon.ico`).
- **1-Line Installers & Release Checksums**: Added `scripts/install.ps1` (Windows), `scripts/install.sh` (Linux), `SHA256SUMS.txt` release generation, `NOTICE`, `SECURITY.md`, and `CHANGELOG.md`.

### Changed
- **Responsive Wide & Compact Sidebar Layout**: Streamlined titlebar, synced backend/model indicator, overlay sheets for Settings/Swarm/Skills/History, and stacked cards in compact docked mode.
- **Lean Locale-Aware CJK Fonts**: Loads the active locale's primary CJK font on demand, lowering idle memory footprint and preventing CJK glyph mixing across `en`, `ko`, `ja`, `zh-CN`, and `es`.
- **5-Language Documentation Overhaul**: Rewrote `README.md`, `README.ko.md`, `README.ja.md`, `README.zh-CN.md`, and `README.es.md` with comparison matrix, companion workflows, 1-line installers, and explicit Google/Gemini non-affiliation & trademark disclaimers.

### Fixed
- **CI & Release Builds**: Removed stale legacy Tauri files (`crates/dock-ui/{build.rs,tauri.conf.json,capabilities/,frontend/}`) that broke `cargo clippy` and release builds.
- **Global Hotkey (`Alt + Space`)**: Wired background global hotkey listener and clean unregister/rebind support in Settings.
- **Multi-Monitor & High-DPI Right-Docking**: Fixed logical-vs-physical coordinate scaling across 100%, 125%, 150%, and 200% display scaling.
- **Pre-Send Secret Guard Coverage**: Now scans and masks both prompt text and inline attached snippets (`@clipboard`, `@error_snap`).
- **Command/Search Palette (`Ctrl + K`)**: Fixed click-to-close state overwrite, added keyboard navigation, and moved workspace search to a cancellable background thread.
- **CJK IME Safety, `Ctrl + V` Scoping & Window Ergonomics**: Prevented premature `Enter` send during IME preedit, scoped clipboard image paste to the focused composer, fixed `@git_diff`, eliminated per-frame worker clones, and refined fullscreen auto-yield detection.

## [0.1.0] - 2026-12-07

### Added
- Initial pure-Rust workspace (`dock-platform`, `dock-backend`, `dock-core`, `dock-ui`) for Windows and Linux.
- 3-backend router with automatic rate-limit fallback (`Gemini CLI`, `Antigravity CLI`, Local OpenAI-compatible AI).
- Pre-send Secret Guard, local SQLite FTS5 history + workspace search, file diff & checkpoint undo, and 5 built-in display languages (`en`, `ko`, `ja`, `zh-CN`, `es`).
