# Changelog

All notable changes to this project will be documented in this file.

## Unreleased

### Changed

- Pinned Rust 1.100.1 and raised the package MSRV to 1.95, the floor required by Slint 1.19.1.
- Updated Slint from 1.17.1 to 1.19.1. The UI stays on Slint language edition 1.18 so `if` and `for` keep the previous layout sizing. Scroll surfaces now set `content-width`, `content-height`, `content-x`, and `content-y` instead of the deprecated `viewport-*` aliases.
- Store packaging now maps Cargo `major.minor.patch` to MSIX `(major+1).minor.patch.0` (0.1.23 becomes 1.1.23.0), because Partner Center rejects versions that start with 0.
- Store builds compile out the GitHub release checker, use the package startup task for "Run at startup", and declare English resources only, with unplated taskbar icons.
- Pull request CI builds, inspects, and registers an MSIX with a non-production identity, and compiles the Inno installer.
- Updated yanked `serde` and `owned_ttf_parser` releases.
- Updated direct crates to `windows` 0.101.0, `rfd` 0.18.0, `toml` 1.2.3, `thiserror` 2.0.21, `anyhow` 1.0.105, and `serde_json` 1.0.157. Slint's Skia, winit, and AccessKit stack still links `windows` 0.62.2.

### Fixed

- The first launch no longer deletes the startup entry created by the installer, and a second workspace no longer removes another workspace's entry.
- Resizing layouts with many windows, or with damaged saved ratios, no longer crashes.
- An unreadable settings file is backed up before a save replaces it.
- "Kill process" refuses a window handle that now belongs to another process.
- A hung application can no longer freeze the dashboard while its icon is read.
- The app bar is registered again after Explorer restarts.
- Saved window sizes and dock thickness are limited to the available screen space.
- The uninstaller waits for Panopticon to exit, removes its startup entry, and removes its logs from `%TEMP%`.
- CI installs `cargo-audit` again, and Pages deployments tolerate the artifact listing delay.

## [0.1.23] - 2026-08-14

### Changed

- Updated direct dependencies to latest compatible releases: Slint 1.17.1, `toml` 1.1.4, `serde` 1.0.229, `serde_json` 1.0.151, `thiserror` 2.0.20, and `anyhow` 1.0.104; refreshed the compatible dependency graph through 2026-08-14.
- Added `docs/DEPENDENCIES.md` with official changelog links, update value, and a locked Cargo
  maintenance contract; added `docs/QUALITY_AUDIT.md` with explicit native-runtime boundaries.
- Migrated the private `.opencode` plugin workspace from npm lockfiles to pnpm 11.20.0 and updated
  `@opencode-ai/plugin` from 1.14.30 to 1.18.16; the folder remains intentionally ignored.
- Local quality gates pass: 170 tests, clippy pedantic, release build, rustdoc, and `cargo audit`
  with zero vulnerabilities; four transitive unmaintained-crate warnings remain documented as debt.
- Replaced stale VS Code tasks with a short, locked Cargo task set and corrected `.gitignore` so `tasks.json` is tracked while local editor state stays ignored.
- Refreshed maintenance docs and removed an unused Win32 icon-drawing helper.
- Centralized eligible-window discovery in one process-aware catalog shared by the dashboard,
  settings, tray, and command palette; regenerated and validated the code map.
- Reduced idle work with adaptive 16/32/64 ms UI scheduling and elapsed-time DWM cadence; release
  runtime evidence measured about 76% fewer idle DWM synchronizations.
- Added accessible semantics and keyboard navigation to custom controls, thumbnails, settings, and
  command-palette results; completed the critical English and Spanish UI copy.
- Aligned filters, shortcuts, presets, empty states, workspace timestamps, spacing, and distribution
  across Settings and the command palette.
- Hardened GitHub update checks with timeouts, HTTP status validation, a 1 MiB response limit, and
  cancellation; added exact 30-day retention for Panopticon-owned daily logs.

### Fixed

- Excluded Panopticon's own windows and localized `TextInputHost` surfaces from all discovery paths.
- Avoided full settings clones and disk writes while refreshing runtime application labels.
- Added visible persistence recovery and explicit, safe-default confirmations with typed results for
  reset and process-termination actions.

## [0.1.22] - 2026-06-29

First downloadable GitHub release built from the current public repository state.

### Changed

- Updated the Rust dependency baseline to Slint 1.17.0 and refreshed the Cargo lockfile.
- Added a pinned Rust 1.96.0 toolchain with clippy/rustfmt components for reproducible local and CI validation.
- Aligned `Justfile`, CI, and contributor docs around locked builds, full-target tests, release builds, rustdoc, and dependency audit.
- Added release artifacts through the GitHub release workflow: portable Windows ZIP and Inno Setup installer.

### Fixed

- Reconciled stale documentation references to Slint 1.15.1, a missing docs preview asset, and untracked VS Code task wrappers.

## [0.1.0] - 2026-06-02

The "definitive public launch" milestone. This release re-aligns the on-disk version number with the `0.1.0` tag for public consumption; the codebase is functionally identical to the preceding `0.1.21` private iteration, with a small set of polish and hygiene changes layered on top.

> If you arrived here from `0.1.21`, `0.1.2`, or `0.1.1`: nothing in your saved data or settings has changed. The version number on this release is a rebrand, not a regression. The four earlier `v0.1.x` GitHub releases remain published for historical reference.

### Added in 0.1.0

- A bilingual UI with English as the default locale and Spanish as a bundled alternative, including localised CLI help, error messages, native dialog titles, and a language selector in settings.
- A `src/app/actions.rs` `AppAction` enum (36 variants) plus `dispatch_action` as the single shared entry point used by shortcuts, tray, command palette, and Slint callbacks; the action/effect layer is now the canonical wiring seam.
- A command palette window (`ui/windows/command_palette_window.slint`, `src/app/command_palette/`) with a static catalog, dynamic command resolution, search-with-recent-boost, and category-prefixed list rendering.
- An App Rules Manager in settings with search, filters, tag chips, suggestions, and per-app controls for hide, aspect ratio, refresh mode, and pinning.
- Performance / refresh mode UX with `realtime` / `balanced` / `battery-saver` / `manual` presets, a status-bar indicator, and per-app interval override.
- A persisted application language setting with `PANOPTICON_LANG` override and live tray tooltip refresh on locale change.

### Changed in 0.1.0

- On-disk version string is `0.1.0` (was `0.1.21`); the `v0.1.21` / `v0.1.2` / `v0.1.1` GitHub tags remain in history and are not modified.
- `Cargo.toml` package version, `docs/PRD.md` documented version, and `CHANGELOG.md` now point to `0.1.0`; the version-bump helper script was removed, so future bumps are made by editing these three files plus tagging the commit manually.
- `cargo clippy` invocations in `AGENTS.md`, `README.md`, `Justfile`, `docs/GETTING_STARTED.md`, and `docs/README.md` now pass `--all-targets` so local checks match the CI workflow.
- `docs/PROJECT_STRUCTURE.md` rewritten to reflect the actual current `src/`, `ui/`, `tests/`, `assets/`, and `docs/` tree (was substantially behind the code).

### Fixed in 0.1.0

- Tray tooltip now refreshes immediately on locale change instead of staying in the previous language until restart.
- Hidden-app fallback labels, saved-profile summaries, tag colour names, and runtime layout labels stay aligned with the selected language.

### Removed in 0.1.0

- `docs/assets/app-showcase.png` and `docs/assets/Diskete.png` (orphan assets; the README no longer references a dashboard screenshot and `Diskete.png` was never referenced).
- `download_icons.ps1` and `gui_smoke_settings.ps1` (host-specific one-off dev scripts; their functionality is already realised in the repo or was never useful outside the maintainer's machine).
- `scripts/bump-version.ps1` (PowerShell release helper; replaced by manual edits of `Cargo.toml` + `docs/PRD.md` + `CHANGELOG.md` plus a `git tag` on the release commit).
- `docs/panopticon_improvement_prd/` (private PRD planning pack; was already excluded by `.gitignore` and is superseded by the implementation it described).

## [0.1.21] - 2026-04-13

> Historical release. The on-disk version was `0.1.21`; functionally superseded by `0.1.0` (2026-06-02), which carries the same code under a re-aligned version number. The `v0.1.21` GitHub release remains published for reference.

### Added in 0.1.21

- a persisted application language setting with English as the default locale and Spanish as a bundled alternative;
- a language selector in the settings window so the UI locale can be changed without editing TOML files by hand;
- localized CLI help and error messages, plus translated titles for the main window, settings window, tag dialog, and native background-image picker.

### Changed in 0.1.21

- user-facing Slint copy now flows through the shared translation layer, including settings navigation, filters, theme/background tools, profile management, keyboard shortcuts, and advanced options;
- layout persistence now uses stable internal storage keys while user-visible layout names come from translations, protecting saved custom ratios when the locale changes;
- quick-start and configuration docs now describe the `language` setting and highlight language selection alongside the rest of the dashboard controls.

### Fixed in 0.1.21

- the tray tooltip now refreshes immediately after changing the active locale instead of staying in the previous language until restart;
- hidden-app fallback labels, saved-profile summaries, tag colour names, and runtime layout labels now stay aligned with the selected language.

## [0.1.2] - 2026-04-13

> Historical release. Superseded by `0.1.0` (2026-06-02). The `v0.1.2` GitHub release remains published for reference.

### Added in 0.1.2

- a broader desktop UI foundation with richer app state, model synchronization, secondary windows, and expanded settings workflows;
- improved window-management plumbing around thumbnails, tray actions, keyboard helpers, renderer selection, and icon handling for the Windows desktop stack.

### Fixed in 0.1.2

- invalid profile names entered via CLI or the settings window are now rejected instead of being silently rewritten or falling back to the current profile when launching an extra instance;
- forced process termination now waits briefly for the target to exit so stale windows disappear more reliably after a kill action.

### Changed in 0.1.2

- the GitHub release workflow now verifies that the pushed tag matches `Cargo.toml` and builds release artifacts with `--locked`;
- user-facing docs now document the Windows-safe profile naming rules used by Panopticon;
- dependencies, fonts, icon handling, and renderer selection were refreshed as part of the UI and infrastructure expansion.

## [0.1.1] - 2026-04-07

> Historical release. Superseded by `0.1.0` (2026-06-02). The `v0.1.1` GitHub release remains published for reference.

### Added in 0.1.1

- application icon support in the system tray and the main window for a more native Windows presentation.

### Changed in 0.1.1

- release tooling, installer assets, and repository ignores were tightened up ahead of the first public maintenance release.

## [0.1.0] - 2026-04-07

> Historical release. The first public tag. Re-used as the version number for the 2026-06-02 rebrand; the `v0.1.0` GitHub release for the 2026-04-07 build remains published for reference.

### Added in 0.1.0

- the initial public release of Panopticon with live DWM thumbnails, multiple layouts, tray integration, local profiles, filters, and on-disk TOML configuration.
