//! Canonical snapshot of user-facing top-level windows.

use panopticon::window_enum::{enumerate_windows, WindowInfo};

/// Latest eligible window discovery shared by dashboard, tray, settings, and palette.
#[derive(Debug, Default)]
pub(crate) struct WindowCatalogSnapshot {
    windows: Vec<WindowInfo>,
}

impl WindowCatalogSnapshot {
    pub(crate) fn refresh(&mut self) {
        self.windows = enumerate_windows();
    }

    pub(crate) fn windows(&self) -> &[WindowInfo] {
        &self.windows
    }
}
