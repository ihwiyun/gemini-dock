---
name: gemini-dock
description: Companion skill for Claude Code to invoke `gemini-dock ask` (second-opinion queries with Secret Guard & automatic 429 fallback) and `gemini-dock search` (fast local FTS5 history and workspace search).
---

# gemini-dock Companion Skill for Claude Code

Use this drop-in skill to call the local `gemini-dock` binary directly from Claude Code for fast second opinions (via Gemini CLI or a local AI model) and instant search across local `gemini-dock` chat history and project files.

> **TOS & Privacy Safe**: `gemini-dock` is an unofficial, independent open-source tool (not affiliated with Google LLC or Anthropic). It only invokes the user's officially installed CLI (`gemini` / `agy`) or local OpenAI-compatible server and reads its own local SQLite database — zero unofficial token extraction, private API hooking, or telemetry.

## Installation

Copy this directory (`integrations/claude-skill`) into one of Claude Code's skill roots:

- **Global (all projects)**: `~/.claude/skills/gemini-dock/SKILL.md`
- **Project-local**: `<workspace>/.claude/skills/gemini-dock/SKILL.md`

Ensure `gemini-dock` is on your `PATH` (or invoke it by full path to the portable executable).

## Available Commands

### 1. Ask a Second Opinion (`gemini-dock ask`)

Dispatches a prompt through `gemini-dock`'s built-in Secret Guard (masks accidental API keys/tokens before sending) and automatic rate-limit fallback (`Gemini Pro` -> `Gemini Flash` -> `Antigravity CLI` -> local Ollama / LM Studio server):

```bash
gemini-dock ask "Check this Rust async shutdown flow for potential deadlocks"
```

Optional flags:

- `--model <id>`: Target a specific model.
- `--no-fallback`: Disable automatic fallback if the selected backend is unavailable or rate-limited.

```bash
gemini-dock ask "Suggest edge-case unit tests for our parser" --model gemini-2.5-pro
gemini-dock ask "Explain this compiler diagnostic briefly" --no-fallback
```

### 2. Search Local History & Project Code (`gemini-dock search`)

Queries `gemini-dock`'s embedded full-text search index across saved conversations and workspace files:

```bash
gemini-dock search "checkpoint undo"
```

## When to Use This Skill

- **Independent Review**: Ask Gemini (or a local model) for a quick second opinion on a tricky diff, architecture trade-off, or bug diagnosis while staying inside Claude Code.
- **Fallback Resilience**: Offload routine lookups to `gemini-dock ask` with automatic fallback across configured backends.
- **Shared Local Context**: Retrieve decisions or troubleshooting notes previously captured in the `gemini-dock` sidebar via `gemini-dock search`.

## Guidelines for Claude Code

1. Check that `gemini-dock` is available on `PATH` before running commands; if not found, tell the user where to grab the binary from GitHub Releases.
2. Keep prompts concise and avoid passing sensitive credentials even though Secret Guard redacts common key patterns automatically.
3. Combine `gemini-dock` outputs with your own verification before modifying repository files.
