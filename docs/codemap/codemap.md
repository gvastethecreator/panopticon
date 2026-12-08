# Code map: panopticon

Generated: 2026-12-08T00:12:27Z | Commit: `e42cea6e8c2c` | Schema: 2
Generation: `2c1c8e78bd8b835145b9f09ce74aef8f8e843ef58d531fc5c4556c6e144a9227`
Scope: . | Inventory: working-tree
Nodes: 106 | Edges: 829 | Flows: 5

## Coverage

- Analysis: **partial**; 90 analyzed of 95 included files.
- Configuration files: 1; omitted untracked files: 0.
- Unresolved references and analysis limits: 30.
- Static references and call paths do not prove runtime execution or test coverage.

## Modules

- `Cargo.toml` | module | Repository | callers: none | callees: none | tests: 0 | entry: none
- `build.rs` | module | Repository | callers: none | callees: none | tests: 0 | entry: none
- `external:rust:anyhow` | external | External | callers: src/app/startup.rs, src/app/tray/icons.rs, src/app/tray/notify.rs | callees: none | tests: 0 | entry: none
- `external:rust:panopticon` | external | External | callers: src/app/action_execution.rs, src/app/action_handlers.rs, src/app/actions.rs, src/app/animation_engine.rs | callees: none | tests: 4 | entry: none
- `external:rust:raw_window_handle` | external | External | callers: src/app/native_runtime.rs | callees: none | tests: 0 | entry: none
- `external:rust:serde` | external | External | callers: src/app/updates.rs, src/i18n.rs, src/layout.rs, src/settings.rs | callees: none | tests: 0 | entry: none
- `external:rust:slint` | external | External | callers: src/app/command_palette/mod.rs, src/app/command_palette/mod.rs, src/app/dwm.rs, src/app/layout_actions.rs | callees: none | tests: 0 | entry: none
- `external:rust:slint_generated` | external | External | callers: src/main.rs | callees: none | tests: 0 | entry: none
- `external:rust:std` | external | External | callers: src/app/action_execution.rs, src/app/action_handlers.rs, src/app/actions.rs, src/app/animation_engine.rs | callees: none | tests: 2 | entry: none
- `external:rust:thiserror` | external | External | callers: src/error.rs | callees: none | tests: 0 | entry: none
- `external:rust:tracing_appender` | external | External | callers: src/logging.rs, src/logging.rs | callees: none | tests: 0 | entry: none
- `external:rust:tracing_subscriber` | external | External | callers: src/logging.rs, src/logging.rs | callees: none | tests: 0 | entry: none
- `external:rust:windows` | external | External | callers: src/app/actions.rs, src/app/animation_engine.rs, src/app/animation_engine.rs, src/app/dock.rs | callees: none | tests: 2 | entry: none
- `scripts/Build-StoreAssets.ps1` | module | Repository | callers: none | callees: none | tests: 0 | entry: none
- `scripts/Build-StoreMsix.ps1` | module | Repository | callers: none | callees: none | tests: 0 | entry: none
- `scripts/Set-StoreIdentity.ps1` | module | Repository | callers: none | callees: none | tests: 0 | entry: none
- `scripts/Test-StoreReadiness.ps1` | module | Repository | callers: none | callees: none | tests: 0 | entry: none
- `src/app/action_execution.rs` | module | Repository | callers: src/app/action_handlers.rs, src/app/actions.rs, src/app/actions.rs, src/app/layout_actions.rs | callees: external:rust:panopticon, external:rust:std, src/app/dock.rs, src/app/dock.rs | tests: 0 | entry: none
- `src/app/action_handlers.rs` | module | Repository | callers: src/app/actions.rs, src/app/actions.rs, src/app/mod.rs | callees: external:rust:panopticon, external:rust:std, src/app/action_execution.rs, src/lib.rs | tests: 0 | entry: none
- `src/app/actions.rs` | module | Repository | callers: src/app/command_palette/mod.rs, src/app/command_palette/mod.rs, src/app/keyboard_actions.rs, src/app/keyboard_actions.rs | callees: external:rust:panopticon, external:rust:std, external:rust:windows, src/app/action_execution.rs | tests: 0 | entry: none
- Showing 20 of 106 nodes. Query `impact --module <path>` or open the HTML hierarchy for the rest.

## Edges

- `src/app/action_execution.rs` -> `external:rust:panopticon` | imports
- `src/app/action_execution.rs` -> `external:rust:std` | imports
- `src/app/action_execution.rs` -> `src/app/dock.rs` | calls
- `src/app/action_execution.rs` -> `src/app/dock.rs` | imports
- `src/app/action_execution.rs` -> `src/app/global_hotkey.rs` | calls
- `src/app/action_execution.rs` -> `src/app/global_hotkey.rs` | imports
- `src/app/action_execution.rs` -> `src/app/native_runtime.rs` | calls
- `src/app/action_execution.rs` -> `src/app/native_runtime.rs` | imports
- `src/app/action_execution.rs` -> `src/app/runtime_support.rs` | calls
- `src/app/action_execution.rs` -> `src/app/runtime_support.rs` | imports
- `src/app/action_execution.rs` -> `src/app/secondary_windows.rs` | calls
- `src/app/action_execution.rs` -> `src/app/secondary_windows.rs` | imports
- `src/app/action_execution.rs` -> `src/app/secondary_windows/settings_window.rs` | calls
- `src/app/action_execution.rs` -> `src/app/settings/apply_effects.rs` | imports
- `src/app/action_execution.rs` -> `src/app/startup.rs` | calls
- `src/app/action_execution.rs` -> `src/app/startup.rs` | imports
- `src/app/action_execution.rs` -> `src/app/ui_translations.rs` | calls
- `src/app/action_execution.rs` -> `src/app/ui_translations.rs` | imports
- `src/app/action_execution.rs` -> `src/app/window_sync.rs` | calls
- `src/app/action_execution.rs` -> `src/app/window_sync.rs` | imports
- `src/app/action_execution.rs` -> `src/lib.rs` | imports
- `src/app/action_handlers.rs` -> `external:rust:panopticon` | imports
- `src/app/action_handlers.rs` -> `external:rust:std` | imports
- `src/app/action_handlers.rs` -> `src/app/action_execution.rs` | calls
- `src/app/action_handlers.rs` -> `src/lib.rs` | imports
- `src/app/actions.rs` -> `external:rust:panopticon` | imports
- `src/app/actions.rs` -> `external:rust:std` | imports
- `src/app/actions.rs` -> `external:rust:windows` | imports
- `src/app/actions.rs` -> `src/app/action_execution.rs` | calls
- `src/app/actions.rs` -> `src/app/action_execution.rs` | imports
- `src/app/actions.rs` -> `src/app/action_handlers.rs` | calls
- `src/app/actions.rs` -> `src/app/action_handlers.rs` | imports
- `src/app/actions.rs` -> `src/app/command_palette/mod.rs` | calls
- `src/app/actions.rs` -> `src/app/command_palette/mod.rs` | imports
- `src/app/actions.rs` -> `src/app/layout_actions.rs` | calls
- `src/app/actions.rs` -> `src/app/layout_actions.rs` | imports
- `src/app/actions.rs` -> `src/app/runtime_effects.rs` | calls
- `src/app/actions.rs` -> `src/app/runtime_effects.rs` | imports
- `src/app/actions.rs` -> `src/app/secondary_windows.rs` | calls
- `src/app/actions.rs` -> `src/app/secondary_windows.rs` | imports
- `src/app/actions.rs` -> `src/app/secondary_windows/settings_window.rs` | calls
- `src/app/actions.rs` -> `src/app/tray_actions.rs` | calls
- `src/app/actions.rs` -> `src/app/tray_actions.rs` | imports
- `src/app/actions.rs` -> `src/app/workspace.rs` | calls
- `src/app/actions.rs` -> `src/lib.rs` | imports
- `src/app/animation_engine.rs` -> `external:rust:panopticon` | imports
- `src/app/animation_engine.rs` -> `external:rust:std` | calls
- `src/app/animation_engine.rs` -> `external:rust:std` | imports
- `src/app/animation_engine.rs` -> `external:rust:windows` | calls
- `src/app/animation_engine.rs` -> `external:rust:windows` | imports
- Showing 50 of 829 edges; JSON contains every edge and its evidence.

## Unknown

- `scripts/Build-StoreAssets.ps1:1`: unsupported-language (.ps1)
- `scripts/Build-StoreMsix.ps1:1`: unsupported-language (.ps1)
- `scripts/Set-StoreIdentity.ps1:1`: unsupported-language (.ps1)
- `scripts/Test-StoreReadiness.ps1:1`: unsupported-language (.ps1)
- `src/app/animation_engine.rs:94`: call-target-symbol-not-resolved (ManagedWindowPreview)
- `src/app/command_palette/mod.rs:61`: call-target-symbol-not-resolved (CommandPaletteWindow)
- `src/app/layout_pipeline.rs:119`: call-target-symbol-not-resolved (ManagedWindowPreview)
- `src/app/managed_window_lifecycle.rs:44`: call-target-symbol-not-resolved (ManagedWindowPreview)
- `src/app/managed_window_reconcile.rs:19`: call-target-symbol-not-resolved (ManagedWindow)
- `src/app/runtime_effects.rs:41`: call-target-symbol-not-resolved (queue_exit_request)
- `src/app/runtime_loop.rs:107`: call-target-symbol-not-resolved (crate)
- `src/app/secondary_windows/dialogs.rs:51`: call-target-symbol-not-resolved (AboutWindow)

## Flows

- Rust main: `src/main.rs` -> `src/app/settings_state.rs` | Static call path reaches src/app/settings_state.rs:new
- Rust main: `src/main.rs` -> `src/app/ui_callbacks.rs` -> `src/app/thumbnail_interactions.rs` -> `src/app/window_menu.rs` -> `src/app/menu_utils.rs` | Static call path reaches src/app/menu_utils.rs:encode_wide
- Rust main: `src/main.rs` -> `src/app/ui_callbacks.rs` -> `src/app/thumbnail_interactions.rs` | Static call path reaches src/app/thumbnail_interactions.rs:activate_window
- Rust main: `src/main.rs` -> `src/app/presentation.rs` -> `src/app/settings/ui.rs` | Static call path reaches src/app/settings/ui.rs:background_fit_to_index
- Rust main: `src/main.rs` -> `src/app/ui_callbacks.rs` -> `src/app/thumbnail_interactions.rs` -> `src/app/icon.rs` | Static call path reaches src/app/icon.rs:bilinear_sample_rgba

## Architecture changes

- Nodes: +0 / -0; edges: +0 / -0.
- Boundary changes: 0; new cycles: 0.

## Read next

- Use `status` before relying on this generation.
- Use `impact --changed` for possible impact and related test evidence.
- Use `diff --before <model> --after <model>` for architecture changes.
