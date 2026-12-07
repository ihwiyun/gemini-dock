# Contributing to `gemini-dock`

Thank you for helping make `gemini-dock` faster, safer, and lighter!

## Non-Negotiable Principles

1. **100% Google ToS Compliance**: Pull requests containing unofficial OAuth token extraction, private API reverse engineering, or IDE hooking will be rejected immediately.
2. **Zero Telemetry**: Never add analytics, crash reporters, or background network calls.
3. **Zero-Idle Overhead**: Do not introduce unconditional `ctx.request_repaint()` calls in `dock-ui`.
4. **GPL-3.0 Licensing**: All contributions are licensed under GPL-3.0.

## Local Development Workflow

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release
```

On Ubuntu/Debian, install GUI development headers first:

```bash
sudo apt-get install -y pkg-config libxkbcommon-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libgtk-3-dev libwayland-dev libxdo-dev
```

## Pull Request Checklist

- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passes with 0 warnings
- [ ] `cargo test --workspace` passes (with new tests for any security, compaction, skill, or tool changes)
- [ ] Verified Google ToS & zero-telemetry rules
