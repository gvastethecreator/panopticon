# Panopticon agent rules

Host catalogs such as `.github/copilot-instructions.md` must point here.

## Agent skills

### Issue tracker

GitHub Issues and Project 9 hold live state. `.scratch/panopticon/` holds synchronized local mirrors. See `docs/agents/issue-tracker.md`.

### Triage labels

`bug`, `enhancement`, `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context app. See `docs/agents/domain.md`.

## Stack

- Language: Rust edition 2021. Pin: `rust-toolchain.toml` (1.100.1). Dependency MSRV: 1.95.
- UI: Slint 1.19.1 with `accessibility`, `compat-1-2`, `raw-window-handle-06`, `backend-winit`, `renderer-skia`. Language edition stays 1.18 so `if` and `for` layout matches 1.17.
- Platform: Windows 10/11 only (Win32, DWM, Shell).
- Direct crates: `windows` 0.101.0, `rfd` 0.18.0, `toml` 1.2.3.
- The `windows` 0.101 crate keeps the Win32 metadata baseline. Many APIs take `Option<HWND>`, `Option<WPARAM>`, or `Option<LPARAM>`. `EnumWindows` callbacks return `windows::core::BOOL`.
- Product runtime is English-only. Legacy Spanish settings deserialize and normalize to English.

## Build

Full local gate, in order. Clippy compiles every target, so the gate does not also run `cargo check`.

- `cargo fmt -- --check`
- `cargo clippy --all-targets --locked -- -D warnings -W clippy::pedantic`
- `cargo test --all-targets --locked`
- `cargo build --release --locked`
- `cargo doc --no-deps --locked`
- `cargo audit`

`just ci` and `.vscode/tasks.json` `♻️ CI` run that gate. `cargo check --locked` stays available when a faster compile is enough.

## Implementation

- Keep `unsafe` blocks small. Every block needs a `SAFETY` comment. Encapsulate handles in wrappers.
- Pure or testable logic: `src/layout.rs`, `src/settings.rs`, `src/theme.rs`.
- OS integration: `src/app/*`, `src/window_enum.rs`, `src/thumbnail.rs`.
- Native tray and popup menus: `src/app/tray.rs`, `src/app/window_menu.rs`. Do not rebuild those menus in Slint.
- Fonts: static Miranda Sans TTF files in `assets/fonts/`. Do not reintroduce variable fonts without a Windows rendering check.
- Settings schema change: update `docs/CONFIGURATION.md` and shortcut copy in `README.md` and `docs/GETTING_STARTED.md`.

## Docs

- Users: `docs/GETTING_STARTED.md`, `docs/CONFIGURATION.md`
- Store packaging: `docs/store/README.md`
