---
name: gemini-dock
description: Companion skill for invoking `gemini-dock` headless CLI commands (`ask` with automatic Secret Guard & rate-limit fallback, and `search` over local FTS5 chat history and workspace files).
---

# gemini-dock Companion Skill for Antigravity

Use this lightweight skill when you want to delegate a focused query to the local `gemini-dock` binary or search past local conversations and workspace files without leaving your Antigravity workflow.

> **TOS & Privacy Safe**: `gemini-dock` is an unofficial, independent open-source tool (not affiliated with Google LLC). It uses only the user's installed official CLI (`gemini` / `agy`) or local OpenAI-compatible AI server and local SQLite storage — zero unofficial OAuth extraction, private API hooking, or telemetry.

## Installation

Copy this directory (`integrations/antigravity-skill`) into one of Antigravity's skill roots:

- **Global (all workspaces)**: `~/.gemini/antigravity/skills/gemini-dock/SKILL.md`
- **Project-local**: `<workspace>/.gemini/skills/gemini-dock/SKILL.md`

Ensure `gemini-dock` is available on your `PATH` (or reference the full path to the portable binary).

## Available Commands

### 1. Ask with Secret Guard & Automatic Rate-Limit Fallback

Run a one-shot prompt through `gemini-dock`'s Secret Guard (which scrubs accidentally pasted API keys/tokens before sending) and automatic backend fallback chain (`Gemini Pro` -> `Gemini Flash` -> `Antigravity CLI` -> local AI server on rate limits or timeouts):

```bash
gemini-dock ask "Summarize the error handling pattern in crates/dock-core/src/security.rs"
```

Optional flags:

- `--model <id>`: Pin a specific model identifier.
- `--no-fallback`: Disable automatic fallback to secondary backends/models.

```bash
gemini-dock ask "Review this SQL migration for locking risks" --model gemini-2.5-pro
gemini-dock ask "Draft a concise commit message for the staged diff" --no-fallback
```

### 2. Search Local Chat History & Workspace Files

Query `gemini-dock`'s local full-text search index (past chats stored in local SQLite plus gitignore-aware workspace file matches):

```bash
gemini-dock search "rate limit fallback"
```

## When to Use This Skill

- **Quota Resilience**: You hit a temporary rate limit on one model and want `gemini-dock ask` to seamlessly route through the user's configured fallback chain (including a local Ollama / LM Studio server).
- **Pre-Send Secret Scrubbing**: You want a quick second opinion on logs or config snippets with automatic secret redaction before dispatch.
- **Cross-Tool Memory**: You previously discussed a bug or architecture trade-off in the `gemini-dock` sidebar and want to pull that local context into Antigravity via `gemini-dock search`.

## Guidelines for Agents

1. Verify `gemini-dock` is installed (`which gemini-dock` or `Get-Command gemini-dock`) before invoking it; if missing, inform the user how to download or build it.
2. Keep prompts passed to `gemini-dock ask` focused and self-contained; avoid passing raw secrets even though Secret Guard is active.
3. Treat `gemini-dock search` output as read-only local context from the user's machine.
