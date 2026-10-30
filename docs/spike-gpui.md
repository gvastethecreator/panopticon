# Spike: main grid on GPUI

Date: 2026-10-30. Question: what does it really cost to move Panopticon from Slint 1.17.1 to GPUI?

Recommendation: **stay on Slint.** GPUI can host the grid. The DWM interop works, and so do click-to-activate, the theme and a tray icon. But GPUI measured worse on startup and memory. It also brings 9 vendored forks and a 30–45 day migration with no gain the user can see.

## What was built

- Worktree `C:\Users\cristian\AppData\Local\Temp\claude\X--agents-matrix\28727781-1484-4e12-8cb2-948b39845d06\scratchpad\panopticon-spike`, local branch `spike/gpui-grid`, based on `8746a80`. The uncommitted changes in `X:\panopticon` are not in it. Nothing is committed or merged.
- New crate `spike-gpui/` (its own `[workspace]`): `src/main.rs` has 325 lines (290 of code), and `Cargo.toml` has 54.
  - About 230 lines are the grid itself.
  - About 60 lines are probes: the startup trace (`PANOPTICON_SPIKE_TRACE=<file>`) and the tray test.
- Reused unchanged: all 13 library modules in `src/` (layout, settings, theme, thumbnail, window_enum, window_ops, i18n, and the rest), compiled through `#[path]`. Slint never enters this build. It reads the user's real settings and never saves them.
- Pinning copied from `X:\miniplay`, which was only read:
  - `gpui-kit = "=0.8.0"` with the `gpui-fast` feature (GPUI 0.3.9 + gpui-fast 0.1.10).
  - `[patch.crates-io]` pointing to 9 forks copied into `spike-gpui/third_party/` (28 MB, with miniplay's patch README).
  - Miniplay's `Cargo.lock` as the starting lock.
- Features: live DWM thumbnails, layout from `compute_layout_custom` (the active layout and its custom ratios), aspect ratio per app, click to activate, the theme from `resolve_ui_theme`, and a 2 s re-enumeration that keeps existing registrations. Grouping, pinned positions and hidden apps reuse `window_ops`.
- Not ported: toolbar, empty state, app icons, scroll and viewport, dragging separators, animations, hover actions, context menu, keyboard, the "last seen" cache, refresh modes per app, dock mode and i18n.

Screenshot of the GPUI spike (left) and Slint (right) with the same 20 windows: `C:\Users\cristian\AppData\Local\Temp\claude\X--agents-matrix\28727781-1484-4e12-8cb2-948b39845d06\scratchpad\panopticon\gpui-vs-slint-1440x900.png`. It is not copied into the repo, because it shows private window content.

## Measurements

Machine: Windows 11, 24 logical cores, 3 monitors, 96 DPI on the test monitor. Both builds use release with `lto = true` and `strip = true`. CARGO_TARGET_DIR is under `C:\Users\cristian\AppData\Local\Temp\cargo-target\`. Startup is the time from launch until a visible top-level window with a title appears, measured 5 times. Idle is 15 s of warmup, then 60 s of sampling with exactly 20 eligible windows (9 user windows + 11 test forms).

| | Slint (full app) | GPUI spike (grid only) |
|---|---|---|
| exe size | 31.4 MB | 21.0 MB |
| Cold release build | 849 s | 1088 s |
| Release rebuild after a one-line change | not measured | 831–843 s (fat LTO relink) |
| Startup, median (runs) | **290 ms** (1731 cold, 335, 290, 227, 236) | **1377 ms** (1840, 1377, 1233, 1246, 1407) |
| Idle CPU (% of one core) | 3.09 % | 2.56 % |
| Working set, average | 79.2 MB | 65.7 MB |
| Private bytes | **38.6 MB** | **94.5 MB** |
| Threads / handles | 8 / 272 | 50 / 544 |

Notes:

- The exe sizes are not a like-for-like comparison. The Slint exe holds the whole app. The spike holds only the grid, but it includes gpui-component and the kit's assets, as a real port would.
- Startup trace for the spike, 4 runs: **1.25–2.07 s pass between `main` and the first `run` callback.** That time goes to GPUI's platform bootstrap: OLE, the DirectWrite text system and the DirectX devices. Settings, theme and enumeration then take 0.16–0.41 s, and the first render follows 15 ms later. The cause inside the bootstrap was not found, because each probe rebuild costs about 14 minutes.
- Idle CPU is about the same on both. The spike re-enumerates every 2 s, like Slint's `refresh_interval_ms = 2000`. Slint does more work on each tick.

## What worked

- **DWM thumbnails on GPUI's HWND.** This worked on the first try. `raw_window_handle::HasWindowHandle` gives the HWND, and `Thumbnail::register(hwnd, source)` works unchanged. The thumbnails draw above GPUI's DirectComposition surface, so `GPUI_DISABLE_DIRECT_COMPOSITION` was not needed. Rects are GPUI logical px × `window.scale_factor()`. Other DWM consumers can show the GPUI window too: the Slint grid shows it.
- **Click to activate.** `on_click` → `SetForegroundWindow` was checked with a real (synthesized) mouse click: Notepad came to the front.
- **Theme.** `UiTheme` hex strings → `rgb()`. It is trivial and needs no new code in `theme.rs`.
- **Tray.** `Shell_NotifyIconW` plus a comctl32 `SetWindowSubclass` on GPUI's HWND. GPUI keeps its state in `GWLP_USERDATA` behind a class wndproc, so a subclass can sit in front of it without breaking GPUI. Hiding and showing through the tray message works, and the thumbnails come back after the window is shown again. The existing `tray/`, `window_menu.rs` and `dock.rs` are plain Win32 with no Slint references. Porting them means rewiring `window_subclass.rs` and the `UI_STATE` thread-locals.

## Friction and gaps

- **Startup is 4.7× slower** (see above). It is not root-caused.
- **Memory:** private bytes are 2.4× higher, and the process runs 50 threads against Slint's 8.
- **Iteration cost:** each change costs about 14 minutes in release with fat LTO. Day-to-day work would need a dev profile like miniplay's (`opt-level = 3` for dependencies). That profile was not measured.
- **DWM rects are updated inside `render()`.** This is fine for a static grid. With scroll and animations, the rects must follow the painted frame through a prepaint/canvas hook, or the thumbnails lag behind the cards.
- **Text wraps by default.** Labels need `whitespace_nowrap` / `min_w_0` / `truncate`, with flexbox rules. The first screenshot had titles split over two lines.
- **Focus:** a synthetic tray message cannot take the foreground. That is Windows' foreground lock and was expected. A real tray click, which carries foreground rights, was not tested. Keyboard focus was not ported.
- **Not tested:** DPI changes across monitors, `TrackPopupMenu` from inside GPUI's loop, and an appbar (`SHAppBarMessage`) for dock mode against GPUI's own bounds tracking.
- Killing the spike leaves a ghost tray icon, because there is no `NIM_DELETE` on exit.

## Effort for a full migration

Assumptions:

- One developer who knows the codebase, working with AI help.
- `gpui-kit` stays at `=0.8.0`, and gpui-component covers inputs, selects, sliders, switches and tabs.
- The UI is ported as it is, with no redesign.
- The UI-free modules and the 170 tests (mostly UI-free) stay as they are.

| Area | Days |
|---|---|
| App shell: state as GPUI entities, `slint::Timer` and `invoke_from_event_loop` → `cx.spawn`, the 92 event-loop/model lines, subclass rewiring, tray, menus, hotkeys | 3–5 |
| Main window at full parity: toolbar, empty state, HICON → image, scroll and viewport, separators, animations, hover actions, context menu, keyboard, "last seen" | 6–9 |
| Dock mode (appbar together with GPUI's window bounds) | 2–3 |
| Settings window: 3,739 + 863 Slint lines, 11 Rust files (4.6k lines), 265 Slint touchpoints | 10–14 |
| About, tag dialog, command palette | 2–3 |
| Theme and i18n across windows, theme transitions | 2–3 |
| Build, CI, installer, keeping the forks vendored | 2–3 |
| Visual parity QA: every window, DPI, multiple monitors | 3–5 |
| **Total** | **30–45** |

## Risks

- **Forks:** 9 vendored crates carry private patches (see `spike-gpui/third_party/README.md`). Kit pulls in both the `gpui-pre` and the `gpui-fast` graphs. Each upgrade means applying the patches again. Sharing one fork with miniplay lowers the cost but couples the release cycles of both apps.
- **Windows maturity:** the startup and memory numbers above, a younger backend than winit with Skia, and miniplay's own open items (DPI, frame cadence, visual acceptance).
- **Accessibility:** both use AccessKit, so parity is likely. It was not tested.
- **Hybrid** (a GPUI grid with Slint secondary windows): Slint and GPUI both want to own the Win32 message loop on the main thread. One process cannot run both cheaply. Splitting them into two processes adds IPC for settings. Rejected.

## Recommendation

**Stay on Slint.** The spike removes the main technical doubt: DWM thumbnails, the tray and activation all work on GPUI. But the measured result is a slower and heavier app. Most of the cost sits in the settings window, and the port gains no feature for the user. Look at GPUI again if one of these happens: GPUI's Windows cold start drops below about 500 ms, Slint blocks a feature, or sharing UI code with miniplay becomes a goal.
