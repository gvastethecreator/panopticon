//! English copy catalog for Panopticon.
//!
//! `Locale::Spanish` remains deserializable so older settings files keep
//! loading, but every lookup resolves to English.

use serde::{Deserialize, Serialize};
use std::sync::RwLock;

// ── Locale type ──────────────────────────────────────────────

/// Persisted UI locale values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Locale {
    #[default]
    English,
    Spanish,
}

static LOCALE: RwLock<Locale> = RwLock::new(Locale::English);

/// Resolve and store the English UI locale.
pub fn init(preferred: Locale) {
    let locale = set_locale(preferred);
    tracing::info!(?locale, "i18n locale resolved");
}

/// Update the active locale and return the effective English value.
#[must_use]
pub fn set_locale(_preferred: Locale) -> Locale {
    let locale = Locale::English;
    *LOCALE
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = locale;
    locale
}

/// Return the active locale.
#[must_use]
pub fn current() -> Locale {
    *LOCALE
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Translate a key from the English catalog.
#[must_use]
pub fn t(key: &str) -> &'static str {
    en(key)
}

/// Format a translated string with a single argument.
#[must_use]
pub fn t_fmt(key: &str, arg: &str) -> String {
    let template = t(key);
    template.replacen("{}", arg, 1)
}

// ── English translations (default) ──────────────────────────

#[allow(
    clippy::too_many_lines,
    clippy::match_same_arms,
    reason = "translation catalogs intentionally reuse the same copy for multiple keys"
)]
fn en(key: &str) -> &'static str {
    match key {
        // ── App identity ──
        "app.name" => "Panopticon",
        "window.main_title" => "Panopticon",
        "window.settings_title" => "Panopticon — Settings",
        "window.tag_title" => "Panopticon — Create tag",
        "window.about_title" => "Panopticon — About",
        "window.command_palette_title" => "Panopticon — Command Palette",

        // ── Locales ──
        "locale.english" => "English",
        "locale.spanish" => "Spanish",

        // ── Layout labels ──
        "layout.grid" => "Grid",
        "layout.mosaic" => "Mosaic",
        "layout.bento" => "Bento",
        "layout.fibonacci" => "Fibonacci",
        "layout.columns" => "Columns",
        "layout.row" => "Row",
        "layout.column" => "Column",

        // ── Window context menu ──
        "menu.hide_from_layout" => "Hide from layout",
        "menu.pin_position" => "Pin app at this position",
        "menu.preserve_aspect" => "Preserve aspect ratio",
        "menu.hide_on_select" => "Hide Panopticon when activating this app",
        "menu.create_tag" => "Create custom tag…",
        "menu.thumbnail_refresh" => "Thumbnail refresh mode",
        "menu.thumbnail_refresh_realtime" => "Realtime",
        "menu.thumbnail_refresh_frozen" => "Frozen",
        "menu.thumbnail_refresh_interval" => "Interval",
        "menu.cell_color" => "Cell colour",
        "menu.use_theme_color" => "Use theme colour",
        "menu.close_window" => "Close window",
        "menu.kill_process" => "Kill process",

        // ── Colour presets ──
        "color.amber" => "Use amber",
        "color.sky" => "Use sky",
        "color.mint" => "Use mint",
        "color.rose" => "Use rose",
        "color.violet" => "Use violet",
        "color.sun" => "Use sun",
        "tag.color.amber" => "Amber",
        "tag.color.sky" => "Sky",
        "tag.color.mint" => "Mint",
        "tag.color.rose" => "Rose",
        "tag.color.violet" => "Violet",
        "tag.color.sun" => "Sun",

        // ── Tray tooltip ──
        "tray.tooltip" => "Panopticon — Live window overview",

        // ── Tray menu ──
        "tray.visibility" => "Visibility",
        "tray.show" => "Show Panopticon",
        "tray.hide" => "Hide to tray",
        "tray.refresh" => "Refresh windows",
        "tray.open_settings" => "Open settings window",
        "tray.open_about" => "About Panopticon",
        "tray.profiles" => "Workspaces",
        "tray.profile_default" => "default",
        "tray.workspaces" => "Workspaces",
        "tray.workspace_default" => "default",
        "tray.layout" => "Layout",
        "tray.next_layout" => "Next layout",
        "tray.lock_layout" => "Lock layout switching",
        "tray.lock_resize" => "Lock cell / column resizing",
        "tray.dock_position" => "Dock position",
        "tray.group_by" => "Group windows by",
        "tray.display" => "Display",
        "tray.show_toolbar" => "Show status bar",
        "tray.show_info" => "Show window info",
        "tray.show_icons" => "Show app icons in cells",
        "tray.always_on_top" => "Keep Panopticon on top",
        "tray.behaviour" => "Behaviour",
        "tray.minimize_to_tray" => "Hide on minimize",
        "tray.close_to_tray" => "Hide on close",
        "tray.cycle_refresh" => "Cycle refresh interval ({})",
        "tray.animate" => "Animate transitions",
        "tray.default_aspect" => "Default: preserve aspect ratio",
        "tray.default_hide" => "Default: hide after activation",
        "tray.start_tray" => "Start hidden in tray",
        "tray.filters" => "Filters",
        "tray.filter_monitor" => "Filter by monitor",
        "tray.all_monitors" => "All monitors",
        "tray.filter_tag" => "Filter by tag",
        "tray.all_tags" => "All tags",
        "tray.filter_app" => "Filter by application",
        "tray.all_apps" => "All applications",
        "tray.restore_hidden" => "Restore hidden apps",
        "tray.restore_all" => "Restore all hidden apps",
        "tray.exit" => "Exit",

        // ── Dock submenu ──
        "dock.none" => "Floating (no dock)",
        "dock.left" => "Left",
        "dock.right" => "Right",
        "dock.top" => "Top",
        "dock.bottom" => "Bottom",

        // ── Grouping submenu ──
        "group.none" => "No grouping",
        "group.application" => "Application",
        "group.monitor" => "Monitor",
        "group.title" => "Window title",
        "group.class" => "Window class",
        "filter.grouped_by" => "grouped by:",

        // ── UI labels (Slint) ──
        "ui.minimized" => "minimized",
        "ui.last_seen" => "LAST SEEN",
        "ui.visible" => "visible",
        "ui.hidden" => "hidden",
        "ui.always_on_top" => "always on top",
        "ui.normal_window" => "normal window",
        "ui.toolbar_hint" => "right-click status bar / M: menu  ·  Esc exit",
        "ui.anim_on" => "anim on",
        "ui.anim_off" => "anim off",

        // ── Empty state ──
        "ui.empty_message" => "No windows available to preview",
        "ui.empty_helper" => {
            "Open or restore any desktop window.\nPanopticon will keep watching from the tray."
        }

        // ── Settings ──
        "settings.hidden_app_fallback" => "Hidden app",
        "settings.dock_hint" => "In dock mode this option is automatically disabled.",
        "settings.filters_hint" => {
            "Filters and grouping are also reflected in the status bar and reorder visible cells."
        }
        "settings.no_saved_profiles" => "No saved workspaces",
        "settings.default_profile" => "default",
        "settings.saved_profiles" => "Saved workspaces: default",
        "settings.saved_profiles_fmt" => "Saved workspaces: {}",
        "settings.current_profile" => "Current workspace: ",
        "settings.profile_label" => "Workspace:",
        "settings.save_profile" => "Save workspace",
        "settings.open_instance" => "Open another instance",
        "settings.no_hidden_hint" => "No hidden apps to restore right now.",
        "settings.no_hidden" => "No hidden apps",
        "settings.hidden_one" => "1 hidden app ready to restore",
        "settings.hidden_many" => "{} hidden apps ready to restore",
        "settings.title" => "Settings",
        "settings.subtitle" => {
            "Customize the dashboard, backgrounds, shortcuts, and overall behavior."
        }
        "settings.profile_badge" => "Profile",
        "settings.nav.behaviour_display.title" => "Behaviour & Display",
        "settings.nav.behaviour_display.subtitle" => {
            "Window behaviour, tray and visible chrome"
        }
        "settings.nav.filters.title" => "Filters",
        "settings.nav.filters.subtitle" => "Monitor, tag, app and hidden-state tools",
        "settings.nav.theme_background.title" => "Theme & Background",
        "settings.nav.theme_background.subtitle" => {
            "Theme presets, solid canvas colour and image"
        }
        "settings.nav.profiles.title" => "Profiles (Workspaces)",
        "settings.nav.profiles.subtitle" => "Save and launch named setups",
        "settings.nav.shortcuts.title" => "Keyboard Shortcuts",
        "settings.nav.shortcuts.subtitle" => "Customize the dashboard key map",
        "settings.nav.advanced.title" => "Advanced Options",
        "settings.nav.advanced.subtitle" => "Layout, refresh cadence and dock behaviour",
        "settings.page.behaviour_display.title" => "Behaviour & Display",
        "settings.page.behaviour_display.subtitle" => {
            "Adjust how the main window behaves, what information is shown, and how it responds to the tray."
        }
        "settings.section.behaviour.title" => "Behaviour",
        "settings.section.behaviour.helper" => {
            "Each option includes a small summary so you do not have to guess what it does."
        }
        "settings.option.language.title" => "Language",
        "settings.option.language.description" => {
            "Panopticon uses English throughout the application."
        }
        "settings.option.always_on_top.title" => "Always on top",
        "settings.option.always_on_top.description" => {
            "Keep Panopticon above other windows even while switching applications."
        }
        "settings.option.animate_transitions.title" => "Animate transitions",
        "settings.option.animate_transitions.description" => {
            "Smooth layout changes, filters, and visual reordering between thumbnails."
        }
        "settings.option.minimize_to_tray.title" => "Minimize to tray",
        "settings.option.minimize_to_tray.description" => {
            "When minimized, hide the app from the desktop while keeping it alive in the system tray."
        }
        "settings.option.close_to_tray.title" => "Close to tray",
        "settings.option.close_to_tray.description" => {
            "Interpret the window close button as hiding to the tray instead of exiting."
        }
        "settings.option.preserve_aspect_ratio.title" => "Preserve aspect ratio by default",
        "settings.option.preserve_aspect_ratio.description" => {
            "New applications will better respect the original proportion of their thumbnails."
        }
        "settings.option.hide_on_select.title" => "Hide after selecting an app",
        "settings.option.hide_on_select.description" => {
            "Hide Panopticon when you activate a window from the dashboard."
        }
        "settings.option.start_in_tray.title" => "Start hidden in tray",
        "settings.option.start_in_tray.description" => {
            "Launch directly in the background for a quieter startup."
        }
        "settings.option.run_at_startup.title" => "Run at startup",
        "settings.option.run_at_startup.description" => {
            "Register Panopticon in the current Windows session so it launches automatically when you sign in."
        }
        "settings.option.lock_layout.title" => "Lock layout changes",
        "settings.option.lock_layout.description" => {
            "Prevent layout changes from the keyboard or the application menu."
        }
        "settings.option.lock_cell_resize.title" => "Lock cell resizing",
        "settings.option.lock_cell_resize.description" => {
            "Disable separator dragging to protect the current composition."
        }
        "settings.section.display.title" => "Display",
        "settings.section.display.helper" => {
            "Controls for layout-at-startup, dock placement, sizing, and dashboard readability."
        }
        "settings.option.show_toolbar.title" => "Show status bar",
        "settings.option.show_toolbar.description" => {
            "Show the dashboard status bar with status summary and quick access to the menu."
        }
        "settings.toolbar_position.top" => "Top",
        "settings.toolbar_position.bottom" => "Bottom",
        "settings.option.toolbar_position.title" => "Status bar position",
        "settings.option.toolbar_position.description" => {
            "Choose whether the status bar stays at the top or bottom of the dashboard."
        }
        "settings.option.show_info.title" => "Show window info above thumbnails",
        "settings.option.show_info.description" => {
            "Add the window and application name above each preview for quick context."
        }
        "settings.option.show_app_icons.title" => "Show app icons in cells",
        "settings.option.show_app_icons.description" => {
            "Render the process icon inside each cell to identify apps faster."
        }
        "settings.page.filters.title" => "Filters",
        "settings.page.filters.subtitle" => {
            "Limit the dashboard by monitor, tags, applications, or groups, and restore hidden apps without leaving this view."
        }
        "settings.option.monitor_filter.title" => "Monitor filter",
        "settings.option.monitor_filter.description" => {
            "Limit the dashboard to a specific monitor when working with multiple displays."
        }
        "settings.option.tag_filter.title" => "Tag filter",
        "settings.option.tag_filter.description" => {
            "Show only applications associated with a specific manual tag."
        }
        "settings.option.app_filter.title" => "Application filter",
        "settings.option.app_filter.description" => {
            "Isolate a specific app when you want to review only its window group."
        }
        "settings.option.group_windows.title" => "Group windows by",
        "settings.option.group_windows.description" => {
            "Visually reorder the list without filtering content, which is ideal for spotting patterns."
        }
        "settings.section.hidden_apps.title" => "Hidden applications",
        "settings.section.hidden_apps.helper" => {
            "Restore hidden apps one by one or all at once from persisted state."
        }
        "settings.section.app_rules.title" => "App Rules Manager",
        "settings.section.app_rules.helper" => {
            "Edit per-app rules for visibility, aspect ratio, hide-on-select, refresh mode, tags, and color."
        }
        "settings.option.app_rules.app.title" => "Application",
        "settings.option.app_rules.app.description" => {
            "Includes running apps and apps with saved rules."
        }
        "settings.option.app_rules.search.placeholder" => "Search by app, id, or tags...",
        "settings.app_rules.filter.all" => "All apps",
        "settings.app_rules.filter.running" => "Running apps",
        "settings.app_rules.filter.saved" => "Saved rules only",
        "settings.app_rules.filter.hidden" => "Hidden apps",
        "settings.app_rules.filter.tagged" => "Tagged apps",
        "settings.app_rules.filter.refresh" => "Custom refresh",
        "settings.app_rules.filter.pinned" => "Pinned apps",
        "settings.app_rules.active.title" => "Active rule",
        "settings.app_rules.active.badge" => "APP RULE",
        "settings.app_rules.hidden.title" => "Hide app in dashboard",
        "settings.app_rules.hidden.description" => {
            "When enabled, this app does not appear in the main grid."
        }
        "settings.app_rules.preserve_aspect.title" => "Preserve aspect ratio",
        "settings.app_rules.preserve_aspect.description" => {
            "Per-app override for the global aspect setting."
        }
        "settings.app_rules.hide_on_select.title" => "Hide Panopticon on select",
        "settings.app_rules.hide_on_select.description" => {
            "Per-app override for hide-on-select behavior."
        }
        "settings.app_rules.refresh_mode.title" => "Thumbnail refresh mode",
        "settings.app_rules.refresh_mode.description" => "Realtime, Frozen, or Interval.",
        "settings.app_rules.refresh_mode.realtime" => "Realtime",
        "settings.app_rules.refresh_mode.frozen" => "Frozen",
        "settings.app_rules.refresh_mode.interval" => "Interval",
        "settings.app_rules.interval.title" => "Interval (ms)",
        "settings.app_rules.interval.description" => {
            "Applied only when mode is Interval."
        }
        "settings.app_rules.tags.title" => "Tags (CSV)",
        "settings.app_rules.tags.description" => "Example: work, browser, stream",
        "settings.app_rules.tags.placeholder" => "work, browser",
        "settings.app_rules.tags.helper" => "Add tags one by one and remove them with a click.",
        "settings.app_rules.tags.add" => "Add tag",
        "settings.app_rules.tags.remove_hint" => "Click a chip to remove it.",
        "settings.app_rules.tags.suggestions_title" => "Quick suggestions",
        "settings.app_rules.tags.suggestion.work" => "work",
        "settings.app_rules.tags.suggestion.browser" => "browser",
        "settings.app_rules.tags.suggestion.dev" => "dev",
        "settings.app_rules.tags.suggestion.stream" => "stream",
        "settings.app_rules.color.title" => "Hex color (optional)",
        "settings.app_rules.color.description" => {
            "Use RRGGBB format, or empty to clear override."
        }
        "settings.app_rules.color.placeholder" => "5CA9FF",
        "settings.app_rules.apply" => "Apply rule",
        "settings.app_rules.reset" => "Reset rule",
        "settings.app_rules.clear_unused" => "Clear inactive rules",
        "settings.app_rules.no_selection" => "Select an application to edit its rule.",
        "settings.app_rules.select_option" => "Select application rule…",
        "settings.app_rules.cleanup.none" => "No inactive rules to clean.",
        "settings.app_rules.cleanup.count" => "{} inactive rules can be cleaned.",
        "settings.page.theme_background.title" => "Theme & Background",
        "settings.page.theme_background.subtitle" => {
            "Pick a theme preset, fine-tune core colours, and combine it with a custom canvas colour and background image."
        }
        "settings.section.theme_grid.title" => "Theme presets",
        "settings.section.theme_grid.helper" => {
            "Pick a preset from a compact list; the theme defines accents, panels, and overall contrast."
        }
        "settings.section.theme_colours.title" => "Theme colours",
        "settings.section.theme_colours.helper" => {
            "Adjust core colours of the active theme. Leave a field empty to keep the preset value."
        }
        "settings.section.canvas_background.title" => "Canvas background",
        "settings.section.canvas_background.helper" => {
            "The canvas colour sits behind the cards and the optional background image."
        }
        "settings.option.custom_canvas_colour.title" => "Custom canvas colour",
        "settings.option.custom_canvas_colour.description" => {
            "Enter a manual RGB hex value if you want a colour outside the quick palette."
        }
        "settings.section.preview.title" => "Preview",
        "settings.section.preview.helper" => {
            "Quick summary of the active background with colour and optional image."
        }
        "settings.section.background_image.title" => "Background image",
        "settings.section.background_image.helper" => {
            "Place an image behind the dashboard and define how it should fit within the canvas."
        }
        "settings.option.image_file.title" => "Image file",
        "settings.option.image_file.description" => {
            "You can paste a path manually or choose it with the native picker."
        }
        "settings.option.image_fit.title" => "Image fit",
        "settings.option.image_fit.description" => {
            "Control whether the image covers, contains, or fills the visible dashboard area."
        }
        "settings.option.image_opacity.title" => "Image opacity",
        "settings.option.image_opacity.description" => {
            "Control how strong the background image should appear over the canvas colour."
        }
        "settings.theme_colours.accent" => "Accent",
        "settings.theme_colours.surface" => "Surface",
        "settings.theme_colours.card" => "Card",
        "settings.theme_colours.text" => "Text",
        "settings.theme_colours.muted" => "Muted",
        "settings.theme_colours.border" => "Border",
        "settings.theme_colours.hint" => "Leave blank to inherit the current preset colour.",
        "settings.fit.cover" => "Cover",
        "settings.fit.contain" => "Contain",
        "settings.fit.fill" => "Fill",
        "settings.fit.preserve" => "Preserve",
        "settings.page.profiles.title" => "Workspaces",
        "settings.page.profiles.subtitle" => {
            "Save complete combinations of settings and open new instances already pointed at the workspace you want."
        }
        "settings.section.edit_profile.title" => "Edit workspace",
        "settings.section.edit_profile.helper" => {
            "Use a short, descriptive name to save or open the current snapshot in another instance."
        }
        "settings.current_profile_card.title" => "Current workspace",
        "settings.option.profile_name.title" => "Workspace name",
        "settings.option.profile_name.description" => {
            "Name used to save this setup or launch another instance with it."
        }
        "settings.section.saved_profiles.title" => "Saved workspaces",
        "settings.section.saved_profiles.helper" => {
            "Summary of detected workspaces plus a reminder of the recommended multi-instance workflow."
        }
        "settings.section.load_profile.title" => "Switch current instance",
        "settings.section.load_profile.helper" => {
            "Load another saved workspace into this running Panopticon window."
        }
        "settings.option.available_profile.title" => "Available workspaces",
        "settings.option.available_profile.description" => {
            "Choose which saved workspace this instance should load right now."
        }
        "settings.tips.title" => "Tips",
        "settings.tips.body" => {
            "- Save the current workspace first if you are about to open another instance.\n- Use simple names like work, stream, or review.\n- Theme, background, and shortcut settings travel with the workspace."
        }
        "settings.page.shortcuts.title" => "Keyboard Shortcuts",
        "settings.page.shortcuts.subtitle" => {
            "Dashboard shortcuts use a single key; global activation accepts Ctrl / Alt / Shift plus a key like P or Space."
        }
        "settings.section.layout_bindings.title" => "Layout bindings",
        "settings.section.layout_bindings.helper" => {
            "Direct assignments for specific layouts, reset, and the general cycle action."
        }
        "settings.shortcut.layout_grid.title" => "Grid layout",
        "settings.shortcut.layout_grid.description" => "Switch to the Grid view instantly.",
        "settings.shortcut.layout_mosaic.title" => "Mosaic layout",
        "settings.shortcut.layout_mosaic.description" => "Switch to the Mosaic layout.",
        "settings.shortcut.layout_bento.title" => "Bento layout",
        "settings.shortcut.layout_bento.description" => "Activate the Bento layout.",
        "settings.shortcut.layout_fibonacci.title" => "Fibonacci layout",
        "settings.shortcut.layout_fibonacci.description" => "Open the Fibonacci composition.",
        "settings.shortcut.layout_columns.title" => "Columns layout",
        "settings.shortcut.layout_columns.description" => "Activate Columns.",
        "settings.shortcut.layout_row.title" => "Row layout",
        "settings.shortcut.layout_row.description" => "Activate the Row view.",
        "settings.shortcut.layout_column.title" => "Column layout",
        "settings.shortcut.layout_column.description" => "Activate the Column view.",
        "settings.shortcut.reset_layout.title" => "Reset layout ratios",
        "settings.shortcut.reset_layout.description" => {
            "Reset custom proportions for the current layout."
        }
        "settings.shortcut.cycle_layout.title" => "Cycle layout",
        "settings.shortcut.cycle_layout.description" => {
            "Advance to the next layout in the internal sequence."
        }
        "settings.section.dashboard_actions.title" => "Dashboard actions",
        "settings.section.dashboard_actions.helper" => {
            "Shortcuts for opening panels, refreshing state, and toggling visible options."
        }
        "settings.shortcut.cycle_theme.title" => "Cycle theme",
        "settings.shortcut.cycle_theme.description" => {
            "Press T for the next theme or Shift+T for the previous one."
        }
        "settings.shortcut.toggle_animations.title" => "Toggle animations",
        "settings.shortcut.toggle_animations.description" => {
            "Enable or disable dashboard transitions."
        }
        "settings.shortcut.toggle_toolbar.title" => "Toggle status bar",
        "settings.shortcut.toggle_toolbar.description" => {
            "Show or hide the dashboard's bottom status bar."
        }
        "settings.shortcut.toggle_window_info.title" => "Toggle window info",
        "settings.shortcut.toggle_window_info.description" => {
            "Show or hide titles and info above thumbnails."
        }
        "settings.shortcut.toggle_always_on_top.title" => "Toggle always on top",
        "settings.shortcut.toggle_always_on_top.description" => {
            "Toggle the always-on-top mode above other apps."
        }
        "settings.shortcut.open_settings.title" => "Open settings",
        "settings.shortcut.open_settings.description" => {
            "Open this window from the main dashboard."
        }
        "settings.shortcut.open_menu.title" => "Open application menu",
        "settings.shortcut.open_menu.description" => {
            "Open the main native menu with quick actions."
        }
        "settings.shortcut.open_command_palette.title" => "Open command palette",
        "settings.shortcut.open_command_palette.description" => {
            "Open the quick command search panel."
        }
        "settings.shortcut.global_activate.title" => "Activate Panopticon globally",
        "settings.shortcut.global_activate.description" => {
            "Bring Panopticon to the foreground from anywhere. Leave empty to disable it."
        }
        "settings.shortcut.refresh_now.title" => "Refresh now",
        "settings.shortcut.refresh_now.description" => {
            "Force a new window enumeration and refresh the dashboard."
        }
        "settings.shortcut.exit_app.title" => "Exit app",
        "settings.shortcut.exit_app.description" => "Close Panopticon from the keyboard.",
        "settings.shortcut.alt_toolbar.title" => "Use Alt as a quick status bar toggle",
        "settings.shortcut.alt_toolbar.description" => {
            "Keep the legacy Windows shortcut to hide or show the status bar with a single Alt press."
        }
        "settings.page.advanced.title" => "Advanced Options",
        "settings.page.advanced.subtitle" => {
            "Manual refresh/update controls and the base cadence used for background window discovery."
        }
        "settings.option.default_layout.title" => "Default layout",
        "settings.option.default_layout.description" => {
            "Choose which layout Panopticon should use each time this profile starts."
        }
        "settings.option.default_layout.docked_description" => {
            "Dock mode automatically uses Column on the sides and Row on the top or bottom, so this selector only applies while floating."
        }
        "settings.option.refresh_interval.title" => "Refresh interval",
        "settings.option.refresh_interval.description" => {
            "Base cadence for enumerating windows and refreshing the dashboard when you do not force a manual refresh."
        }
        "settings.refresh_mode.realtime" => "Realtime",
        "settings.refresh_mode.balanced" => "Balanced",
        "settings.refresh_mode.battery_saver" => "Battery Saver",
        "settings.refresh_mode.manual" => "Manual",
        "settings.section.refresh_performance.title" => "Refresh performance mode",
        "settings.section.refresh_performance.helper" => {
            "Realtime/Balanced/Battery Saver set cadence automatically. Manual uses the explicit interval below."
        }
        "settings.option.refresh_performance_mode.title" => "Refresh performance mode",
        "settings.option.refresh_performance_mode.description" => {
            "Global cadence profile for window discovery and refresh."
        }
        "settings.refresh_mode.active.title" => "Active mode",
        "settings.refresh_mode.active.realtime" => "Realtime (1s)",
        "settings.refresh_mode.active.balanced" => "Balanced (2s)",
        "settings.refresh_mode.active.battery" => "Battery Saver (5s)",
        "settings.refresh_mode.active.manual" => "Manual (uses explicit interval)",
        "settings.section.manual_refresh.title" => "Manual refresh",
        "settings.section.manual_refresh.helper" => {
            "Use this section to force a window refresh or to check for updates immediately."
        }
        "settings.section.dock_thickness.title" => "Dock thickness",
        "settings.section.dock_thickness.helper" => {
            "For a side dock, width is used; for top/bottom, height is used. Values are clamped to safe minimums."
        }
        "settings.section.floating_window_size.title" => "Floating window size",
        "settings.section.floating_window_size.helper" => {
            "When dock mode is disabled, these values track the floating window size and are clamped to safe minimums."
        }
        "settings.option.thumbnail_render_scale.title" => "Thumbnail render scale",
        "settings.option.thumbnail_render_scale.description" => {
            "Choose 25%, 50%, 75%, or 100% thumbnail detail. Lower values trade sharpness for better performance while keeping the card footprint nearly the same."
        }
        "settings.label.width" => "Width",
        "settings.label.height" => "Height",
        "settings.version_label" => "Version:",
        "settings.update_status.idle" => "Update check pending",
        "settings.update_status.checking" => "Checking for updates…",
        "settings.update_status.up_to_date" => "Up to date ({})",
        "settings.update_status.available" => "New version available ({})",
        "settings.update_status.failed" => "Update check failed",
        "settings.update_status.store_managed" => "Updates are managed by Microsoft Store",
        "settings.persistence_status.failed" => {
            "Changes are active for this session, but could not be saved. Check the logs and try again."
        }
        "settings.persistence_status.failed_title" => "Settings were not saved",
        "settings.persistence.retry" => "Retry save",
        "settings.persistence.open_logs" => "Open logs",
        "settings.update.cancel" => "Cancel update check",
        "settings.option.center_secondary.title" => "Center secondary windows",
        "settings.option.center_secondary.description" => {
            "Open Settings, About, Command Palette and tag dialogs centered on the monitor."
        }
        "settings.app_rules.pinned_slot.title" => "Pinned slot",
        "settings.app_rules.pinned_slot.description" => {
            "0 = unpinned. Positive values reserve a preferred slot."
        }
        "settings.app_rules.pinned_slot.conflict" => "Pinned slot conflict",
        "settings.theme_catalog.title" => "Theme catalog",
        "settings.theme_catalog.description" => {
            "Select any installed theme. Preview cards show a bounded subset."
        }
        "settings.workspace.display_name.title" => "Display name",
        "settings.workspace.display_name.description" => "Friendly name shown in workspace lists.",
        "settings.workspace.description.title" => "Description",
        "settings.workspace.description.description" => {
            "Optional note to remember what this workspace is for."
        }
        "settings.workspace.name_placeholder" => "workspace-a",
        "settings.workspace.display_name_placeholder" => "Work · Deep focus",
        "settings.workspace.description_placeholder" => "Pinned apps + filters for design review sessions",
        "settings.workspace.action.duplicate" => "Duplicate",
        "settings.workspace.action.rename" => "Rename",
        "settings.workspace.action.delete" => "Delete",
        "settings.workspace.action.failed" => "Workspace action failed",
        "settings.workspace.action.completed" => "Workspace action completed",
        "settings.workspace.active" => "ACTIVE",
        "settings.workspace.default" => "DEFAULT",
        "settings.workspace.metadata.title" => "Selected workspace metadata",
        "settings.workspace.name_label" => "Workspace",
        "settings.workspace.updated_label" => "Last updated",
        "settings.workspace.created_label" => "Created",
        "settings.workspace.runtime_status_label" => "Runtime status",
        "settings.workspace.not_saved" => "Not saved yet",
        "settings.workspace.unknown" => "Unknown",
        "settings.workspace.no_runtime" => "No runtime diagnostics yet",
        "settings.workspace.running" => "RUNNING",
        "settings.workspace.modified" => "MODIFIED",
        "settings.workspace.feedback.saved" => "Workspace {} saved successfully.",
        "settings.workspace.feedback.save_failed" => "Failed to save the workspace. Check logs for details.",
        "settings.workspace.feedback.opened" => "Opened a new instance for {}.",
        "settings.workspace.feedback.open_failed" => "Could not open a new instance for this workspace.",
        "settings.workspace.feedback.duplicate_requires_name" => "Duplicate requires a non-default workspace name.",
        "settings.workspace.feedback.duplicate_failed" => "Failed to duplicate the workspace. Check logs for details.",
        "settings.workspace.feedback.duplicated" => "Workspace duplicated into {}.",
        "settings.workspace.feedback.default_rename" => "The default workspace cannot be renamed.",
        "settings.workspace.feedback.rename_requires_name" => "Rename requires a non-default workspace name.",
        "settings.workspace.feedback.same_name" => "Source and target workspace names are identical.",
        "settings.workspace.feedback.rename_title" => "Rename workspace",
        "settings.workspace.feedback.rename_confirm" => "Rename workspace {}?",
        "settings.workspace.feedback.rename_cancelled" => "Rename cancelled.",
        "settings.workspace.feedback.rename_failed" => "Failed to rename the workspace. Check logs for details.",
        "settings.workspace.feedback.renamed" => "Workspace renamed to {}.",
        "settings.workspace.feedback.default_delete" => "The default workspace cannot be deleted.",
        "settings.workspace.feedback.delete_title" => "Delete workspace",
        "settings.workspace.feedback.delete_confirm" => "Delete workspace '{}'? This action cannot be undone.",
        "settings.workspace.feedback.delete_cancelled" => "Delete cancelled.",
        "settings.workspace.feedback.delete_failed" => "Failed to delete the workspace. Check logs for details.",
        "settings.workspace.feedback.deleted" => "Workspace '{}' deleted.",
        "settings.workspace.feedback.loaded" => "Loaded {} in this instance.",
        "settings.workspace.feedback.load_failed" => "Failed to load the selected workspace.",
        "settings.shortcut.search_placeholder" => "Search shortcuts…",
        "settings.shortcut.alt_toolbar.compact" => "Use Alt as quick status bar toggle",
        "settings.shortcut.record" => "Record shortcut",
        "settings.shortcut.stop_recording" => "Stop recording",
        "settings.shortcut.recording_title" => "Recording shortcut",
        "settings.shortcut.recording_idle_title" => "Shortcut recording",
        "settings.shortcut.feedback.select_target" => "Click a Rec button beside a shortcut field to start recording.",
        "settings.shortcut.feedback.global_manual" => "Global activate uses modifier chords (Ctrl/Alt/Shift). Enter that one manually.",
        "settings.shortcut.feedback.press_key" => "Press a key for '{}'. Press Esc to cancel.",
        "settings.shortcut.feedback.stopped" => "Shortcut recording stopped.",
        "settings.shortcut.feedback.cancelled" => "Shortcut recording cancelled.",
        "settings.shortcut.feedback.unsupported" => "Unsupported key. Try letters, digits, Tab, Enter, Space, or Esc.",
        "settings.shortcut.feedback.no_target" => "No shortcut target selected. Click a Rec button first.",
        "settings.shortcut.feedback.unknown_target" => "Unknown shortcut target. Choose a field and try again.",
        "settings.shortcut.feedback.recorded" => "Recorded {}.",
        "settings.shortcut.target.layout_column" => "Layout column",
        "settings.shortcut.target.reset_layout" => "Reset layout",
        "settings.shortcut.target.cycle_layout" => "Cycle layout",
        "settings.shortcut.target.toggle_toolbar" => "Toggle toolbar",
        "settings.shortcut.target.toggle_animations" => "Toggle animations",
        "settings.shortcut.target.toggle_window_info" => "Toggle window info",
        "settings.shortcut.target.open_settings" => "Open settings",
        "settings.shortcut.target.open_menu" => "Open menu",
        "settings.shortcut.target.open_command_palette" => "Open command palette",
        "settings.shortcut.target.refresh_now" => "Refresh now",
        "settings.shortcut.target.exit_app" => "Exit app",
        "settings.shortcut.target.toggle_always_on_top" => "Always on top",
        "settings.shortcut.target.global_activate" => "Global activate",
        "settings.shortcut.target.fallback" => "Shortcut",
        "settings.shortcut.section.global" => "GLOBAL SHORTCUTS",
        "settings.shortcut.section.layout_selection" => "LAYOUT SELECTION",
        "settings.shortcut.section.layout_selection_helper" => "Quickly switch between layouts.",
        "settings.shortcut.section.layout_controls" => "LAYOUT CONTROLS",
        "settings.shortcut.section.layout_controls_helper" => {
            "Additional layout actions and adjustments."
        }
        "settings.shortcut.section.dashboard_actions" => "DASHBOARD ACTIONS",
        "settings.shortcut.section.dashboard_actions_helper" => "Control the dashboard experience.",
        "settings.shortcut.section.ui_toggles" => "UI TOGGLES",
        "settings.shortcut.section.navigation" => "NAVIGATION",
        "settings.shortcut.section.system" => "SYSTEM",
        "settings.layout_presets.title" => "Layout presets",
        "settings.layout_presets.helper" => {
            "Save, apply, or delete named ratio snapshots for the current layout."
        }
        "settings.layout_presets.name_placeholder" => "Focus grid",
        "settings.layout_presets.save_current" => "Save current",
        "settings.layout_presets.saved_title" => "Saved presets",
        "settings.layout_presets.saved_description" => {
            "Apply one preset to restore its layout ratios."
        }
        "settings.layout_presets.apply" => "Apply preset",
        "settings.layout_presets.delete" => "Delete preset",
        "settings.layout_presets.status" => "Preset status",
        "settings.layout_presets.feedback.select_or_save" => "Select a preset to apply or delete, or save current ratios as a new snapshot.",
        "settings.layout_presets.feedback.empty" => "No layout presets saved yet. Save current layout ratios to create one.",
        "settings.layout_presets.feedback.enter_name" => "Enter a preset name before saving.",
        "settings.layout_presets.feedback.save_persist_failed" => "Saved in memory, but failed to persist preset to disk.",
        "settings.layout_presets.feedback.saved" => "Saved layout preset '{}'.",
        "settings.layout_presets.feedback.select_apply" => "Select a preset to apply.",
        "settings.layout_presets.feedback.apply_missing" => "Could not apply the preset. It may have been renamed or deleted.",
        "settings.layout_presets.feedback.apply_persist_failed" => "Applied in memory, but failed to persist preset changes.",
        "settings.layout_presets.feedback.applied" => "Applied layout preset '{}'.",
        "settings.layout_presets.feedback.select_delete" => "Select a preset to delete.",
        "settings.layout_presets.feedback.deleted" => "Deleted layout preset '{}'.",
        "settings.layout_presets.feedback.delete_missing" => "Could not delete the preset. It may have already been removed.",
        "settings.option.dock_position.title" => "Dock position",
        "settings.option.dock_position.description" => {
            "Turn the window into a docked appbar or leave it floating as a free panel."
        }

        // ── Tag dialog ──
        "tag.title" => "Create custom tag",
        "tag.application" => "Application: ",
        "tag.name_label" => "Tag name",
        "tag.preset_colour" => "Preset colour",
        "tag.create_assign" => "Create and assign",

        // ── Theme ──
        "theme.classic_name" => "Classic Panopticon",
        "theme.classic_subtitle" => {
            "Uses the current canvas colour as the base background."
        }

        // ── Actions and dialogs ──
        "action.restore_selected" => "Restore selected",
        "action.restore_all" => "Restore all",
        "action.browse_image" => "Browse image…",
        "action.clear_image" => "Clear image",
        "action.refresh_now" => "Refresh now",
        "action.check_updates" => "Check updates",
        "action.auto_apply" => "Changes apply automatically.",
        "action.about" => "About",
        "action.load_profile" => "Load profile",
        "action.reset_defaults" => "Reset defaults",
        "action.close" => "Close",
        "dialog.choose_background_image" => "Choose dashboard background image",
        "dialog.reset_defaults.title" => "Reset all settings?",
        "dialog.reset_defaults.description" => {
            "This replaces the current workspace settings with Panopticon defaults. This cannot be undone."
        }
        "dialog.reset_defaults.success_title" => "Settings reset",
        "dialog.reset_defaults.success" => "Default settings were restored and applied.",
        "dialog.reset_defaults.failed_title" => "Settings reset failed",
        "dialog.reset_defaults.failed" => {
            "Defaults were applied in memory, but Panopticon could not save them. Check the warning in Settings."
        }
        "dialog.kill_process.title" => "Kill process?",
        "dialog.kill_process.description" => {
            "This force-closes {} and may discard unsaved work. Continue?"
        }
        "dialog.kill_process.success_title" => "Process terminated",
        "dialog.kill_process.success" => "The selected application process was terminated.",
        "dialog.kill_process.failed_title" => "Could not terminate process",
        "dialog.kill_process.failed" => {
            "Panopticon could not terminate the selected process. It may have closed already or require elevated permission."
        }

        // ── Command palette ──
        "command_palette.title" => "Command Palette",
        "command_palette.helper" => "Search and run layout, settings, and system commands.",
        "command_palette.search_placeholder" => "Type a command…",
        "command_palette.commands_title" => "Commands",
        "command_palette.commands_helper" => "Use ↑/↓ to select, Enter to run, and Esc to close.",
        "command_palette.run" => "Run",
        "command_palette.no_available" => "No commands available",
        "command_palette.no_results" => "No commands found",
        "command.category.layout" => "Layout",
        "command.category.theme" => "Theme",
        "command.category.system" => "System",
        "command.category.settings" => "Settings",
        "command.category.filters" => "Filters",
        "command.category.windows" => "Windows",
        "command.category.workspace" => "Workspace",
        "command.layout_cycle" => "Layout: Cycle",
        "command.layout_grid" => "Layout: Grid",
        "command.layout_mosaic" => "Layout: Mosaic",
        "command.layout_bento" => "Layout: Bento",
        "command.layout_fibonacci" => "Layout: Fibonacci",
        "command.layout_columns" => "Layout: Columns",
        "command.layout_row" => "Layout: Row",
        "command.layout_column" => "Layout: Column",
        "command.layout_reset_ratios" => "Layout: Reset ratios",
        "command.theme_cycle" => "Theme: Cycle",
        "command.refresh_now" => "Refresh: Run now",
        "command.restore_all_hidden" => "Windows: Restore all hidden apps",
        "command.open_settings" => "Open Settings",
        "command.settings_behavior" => "Settings: Behavior & Display",
        "command.settings_filters" => "Settings: Filters",
        "command.settings_workspaces" => "Settings: Workspaces",
        "command.settings_shortcuts" => "Settings: Shortcuts",
        "command.settings_advanced" => "Settings: Advanced",
        "command.open_about" => "Open About",
        "command.open_menu" => "Open App Menu",
        "command.clear_all_filters" => "Filters: Clear all",
        "command.clear_monitor_filter" => "Filters: Clear monitor",
        "command.clear_tag_filter" => "Filters: Clear tag",
        "command.clear_app_filter" => "Filters: Clear app",
        "command.toggle_animations" => "Toggle Animations",
        "command.toggle_toolbar" => "Toggle Status Bar",
        "command.toggle_window_info" => "Toggle Window Info",
        "command.toggle_always_on_top" => "Toggle Always On Top",
        "command.workspace_load_default" => "Workspace: Load default",
        "command.workspace_open_default" => "Workspace: Open default in new instance",
        "command.workspace_load" => "Workspace: Load {}",
        "command.workspace_open" => "Workspace: Open {} in new instance",
        "command.filter_monitor" => "Filters: Monitor {}",
        "command.filter_tag" => "Filters: Tag {}",
        "command.hide_app" => "Windows: Hide {}",
        "command.filter_app" => "Filters: App {}",
        "command.restore_hidden_app" => "Windows: Restore hidden {}",
        "command.exit" => "Exit Panopticon",

        // ── About window ──
        "about.title" => "About Panopticon",
        "about.subtitle" => {
            "A native Windows dashboard for exploring open windows through live DWM thumbnails."
        }
        "about.version_title" => "Version",
        "about.update_available" => "Update available",
        "about.description_title" => "Application",
        "about.description_body" => {
            "Panopticon helps you preview, organize, and activate live desktop windows from a single local control room."
        }
        "about.credits_title" => "Credits",
        "about.credits_body" => {
            "Created by gvastethecreator.\nBuilt with Rust, Slint, windows-rs, and the Desktop Window Manager thumbnail APIs.\nUI icons by HugeIcons.\nLicense: MIT."
        }

        // ── Validation / CLI ──
        "settings.profile_invalid_chars" => {
            "Profile name contains invalid Windows filename characters: {}"
        }
        "settings.workspace_invalid_chars" => {
            "Workspace name contains invalid Windows filename characters: {}"
        }
        "settings.profile_empty_name" => "Profile name cannot be empty",
        "settings.workspace_empty_name" => "Workspace name cannot be empty",
        "cli.usage_heading" => "Usage:",
        "cli.options_heading" => "Options:",
        "cli.profile_option_help" => {
            "Load or create the named profile from %APPDATA%\\Panopticon\\profiles\\<name>.toml"
        }
        "cli.workspace_option_help" => {
            "Load or create the named workspace from %APPDATA%\\Panopticon\\workspaces\\<name>.toml"
        }
        "cli.help_option_help" => "Show this help text",
        "cli.help_option_version" => "Show the current Panopticon version",
        "cli.missing_profile_value" => "Missing value for --profile",
        "cli.missing_workspace_value" => "Missing value for --workspace",
        "cli.unknown_argument" => "Unknown argument: {}",

        // ── Fallback ──
        other => {
            tracing::warn!(key = other, "missing i18n key");
            "[?]"
        }
    }
}

// ── Tests ────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_key_returns_fallback() {
        assert_eq!(en("nonexistent.key"), "[?]");
    }

    #[test]
    fn legacy_spanish_preference_keeps_current_locale_english() {
        assert_eq!(set_locale(Locale::Spanish), Locale::English);
        assert_eq!(current(), Locale::English);
        assert_eq!(t("menu.close_window"), "Close window");
        assert_eq!(set_locale(Locale::English), Locale::English);
        assert_eq!(current(), Locale::English);
    }

    #[test]
    fn critical_settings_and_command_keys_are_complete_in_english() {
        const CRITICAL_KEYS: &[&str] = &[
            "window.command_palette_title",
            "settings.persistence_status.failed",
            "settings.persistence_status.failed_title",
            "settings.persistence.retry",
            "settings.persistence.open_logs",
            "settings.update.cancel",
            "settings.option.center_secondary.title",
            "settings.app_rules.pinned_slot.title",
            "settings.theme_catalog.title",
            "settings.workspace.metadata.title",
            "settings.workspace.description_placeholder",
            "settings.workspace.feedback.rename_confirm",
            "settings.workspace.feedback.delete_confirm",
            "settings.shortcut.search_placeholder",
            "settings.shortcut.record",
            "settings.shortcut.feedback.press_key",
            "settings.shortcut.feedback.recorded",
            "settings.shortcut.target.open_command_palette",
            "settings.layout_presets.title",
            "settings.layout_presets.feedback.empty",
            "settings.layout_presets.feedback.applied",
            "dialog.reset_defaults.title",
            "dialog.kill_process.title",
            "command_palette.title",
            "command_palette.helper",
            "command_palette.search_placeholder",
            "command_palette.commands_title",
            "command_palette.commands_helper",
            "command_palette.run",
            "command_palette.no_available",
            "command_palette.no_results",
            "command.category.layout",
            "command.category.theme",
            "command.category.system",
            "command.category.settings",
            "command.category.filters",
            "command.category.windows",
            "command.category.workspace",
            "command.layout_cycle",
            "command.layout_grid",
            "command.layout_mosaic",
            "command.layout_bento",
            "command.layout_fibonacci",
            "command.layout_columns",
            "command.layout_row",
            "command.layout_column",
            "command.layout_reset_ratios",
            "command.theme_cycle",
            "command.refresh_now",
            "command.restore_all_hidden",
            "command.open_settings",
            "command.settings_behavior",
            "command.settings_filters",
            "command.settings_workspaces",
            "command.settings_shortcuts",
            "command.settings_advanced",
            "command.open_about",
            "command.open_menu",
            "command.clear_all_filters",
            "command.clear_monitor_filter",
            "command.clear_tag_filter",
            "command.clear_app_filter",
            "command.toggle_animations",
            "command.toggle_toolbar",
            "command.toggle_window_info",
            "command.toggle_always_on_top",
            "command.workspace_load_default",
            "command.workspace_open_default",
            "command.workspace_load",
            "command.workspace_open",
            "command.filter_monitor",
            "command.filter_tag",
            "command.hide_app",
            "command.filter_app",
            "command.restore_hidden_app",
            "command.exit",
        ];

        for key in CRITICAL_KEYS {
            assert_ne!(en(key), "[?]", "missing English translation: {key}");
        }
    }
}
