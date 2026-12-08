# Contributing to Panopticon

Thanks for taking the time to contribute.

## Before you start

- Read `README.md`.
- If the change affects settings, also update `docs/CONFIGURATION.md`.

## Local setup

```bash
git clone https://github.com/gvastethecreator/panopticon.git
cd panopticon
cargo check --locked
```

`rust-toolchain.toml` pins Rust 1.100.1. `cargo check --locked` is the fast compile. The pull-request gate is below.

## Project rules

### Minimum quality

Before you open a PR, run:

```bash
cargo fmt -- --check
cargo clippy --all-targets --locked -- -D warnings -W clippy::pedantic
cargo test --all-targets --locked
cargo build --release --locked
cargo doc --no-deps --locked
cargo audit
```

The repository pins Rust in `rust-toolchain.toml`; use that toolchain for local checks. Clippy includes the compile check, so the full gate does not repeat `cargo check`. Install `cargo-audit` to run the dependency audit. VS Code users can run the same workflow from `.vscode/tasks.json`, especially `♻️ CI`.

### `unsafe`

Every `unsafe` block must document its invariant with a `// SAFETY:` comment.

### Visible changes

If you change a user-visible feature:

- update `README.md`;
- document the new or changed behavior;
- add tests if the change touches pure logic or persistence.

### PR style

- Keep changes small and coherent.
- Explain the **why**, not just the **what**.
- Avoid mixing unrelated refactors with a feature or fix.

## Important code areas

- `src/main.rs`: argument handling and application startup.
- `src/app/runtime_loop.rs`: timers and window refresh scheduling.
- `src/window_enum.rs`: window discovery and filtering.
- `src/settings.rs`: TOML persistence, per-app rules, tags, and filters.
- `src/app/tray.rs`: tray integration and menus.
- `src/layout.rs`: pure, testable layouts.

## Useful contribution ideas

- Improve the tag editor inside the UI.
- Packaging and installer.
- Fully opt-in telemetry for diagnostics.
- Screenshots or GIFs for documentation.
- More tests for settings and filter flows.

## Bug reports

Use the corresponding issue template and include:

- Windows version
- exact reproduction steps
- relevant logs from `%TEMP%/panopticon/logs/`
