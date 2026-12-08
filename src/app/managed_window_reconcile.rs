//! Pure reconciliation between discovered `WindowInfo` values and `ManagedWindow` state.

use std::collections::HashMap;

use panopticon::window_enum::WindowInfo;

use crate::ManagedWindow;

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct ReconcileOutcome {
    pub(crate) changed: bool,
    pub(crate) removed: usize,
    pub(crate) added: usize,
    pub(crate) metadata_updated: usize,
    pub(crate) icon_invalidations: Vec<String>,
}

pub(crate) fn new_managed_window(info: WindowInfo) -> ManagedWindow {
    ManagedWindow::new(info)
}

pub(crate) fn reconcile_managed_windows(
    windows: &mut Vec<ManagedWindow>,
    discovered: Vec<WindowInfo>,
) -> ReconcileOutcome {
    if windows.len() == discovered.len()
        && windows.iter().zip(&discovered).all(|(managed, fresh)| {
            managed.info.hwnd == fresh.hwnd && !window_metadata_changed(&managed.info, fresh)
        })
    {
        return ReconcileOutcome::default();
    }

    let mut previous: HashMap<_, _> = windows
        .drain(..)
        .enumerate()
        .map(|(index, managed)| (managed.info.hwnd.0 as isize, (index, managed)))
        .collect();
    let mut outcome = ReconcileOutcome::default();

    for (index, fresh) in discovered.into_iter().enumerate() {
        let managed = if let Some((previous_index, mut managed)) =
            previous.remove(&(fresh.hwnd.0 as isize))
        {
            outcome.changed |= previous_index != index;
            if window_metadata_changed(&managed.info, &fresh) {
                if should_reset_cached_icon(&managed.info, &fresh) {
                    push_unique(&mut outcome.icon_invalidations, managed.info.app_id.clone());
                    if fresh.app_id != managed.info.app_id {
                        push_unique(&mut outcome.icon_invalidations, fresh.app_id.clone());
                    }
                    managed.invalidate_cached_icon();
                }
                managed.info = fresh;
                outcome.metadata_updated += 1;
            }
            managed
        } else {
            outcome.added += 1;
            new_managed_window(fresh)
        };
        windows.push(managed);
    }

    outcome.removed = previous.len();
    outcome.changed |= outcome.removed > 0 || outcome.added > 0 || outcome.metadata_updated > 0;
    outcome
}

fn push_unique(values: &mut Vec<String>, value: String) {
    if !values.contains(&value) {
        values.push(value);
    }
}

fn window_metadata_changed(current: &WindowInfo, fresh: &WindowInfo) -> bool {
    fresh.app_id != current.app_id
        || fresh.class_name != current.class_name
        || fresh.monitor_name != current.monitor_name
        || fresh.process_name != current.process_name
        || fresh.process_path != current.process_path
        || fresh.title != current.title
}

fn should_reset_cached_icon(current: &WindowInfo, fresh: &WindowInfo) -> bool {
    fresh.app_id != current.app_id || fresh.process_path != current.process_path
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::c_void;
    use windows::Win32::Foundation::{HWND, RECT};

    fn window_info(
        hwnd_value: usize,
        title: &str,
        app_id: &str,
        process_name: &str,
        process_path: Option<&str>,
        class_name: &str,
        monitor_name: &str,
    ) -> WindowInfo {
        WindowInfo {
            hwnd: HWND(hwnd_value as *mut c_void),
            process_id: hwnd_value as u32,
            title: title.to_owned(),
            app_id: app_id.to_owned(),
            process_name: process_name.to_owned(),
            process_path: process_path.map(str::to_owned),
            class_name: class_name.to_owned(),
            monitor_name: monitor_name.to_owned(),
        }
    }

    #[test]
    fn new_managed_window_uses_clean_runtime_defaults() {
        let managed = new_managed_window(window_info(
            1,
            "Alpha",
            "app:alpha",
            "Alpha",
            Some("C:/Alpha.exe"),
            "AlphaClass",
            "DISPLAY1",
        ));

        assert!(managed.preview.thumbnail.is_none());
        assert_eq!(managed.preview.source_size.cx, 800);
        assert_eq!(managed.preview.source_size.cy, 600);
        assert_eq!(managed.target_rect, RECT::default());
        assert_eq!(managed.display_rect, RECT::default());
        assert!(managed.preview.last_thumb_update.is_none());
        assert!(managed.preview.last_thumb_dest.is_none());
        assert!(!managed.preview.last_thumb_visible);
        assert!(managed.preview.cached_icon.is_none());
    }

    #[test]
    fn reconcile_adds_removes_updates_and_preserves_order() {
        let mut windows = vec![
            new_managed_window(window_info(
                1,
                "Alpha",
                "app:alpha",
                "Alpha",
                Some("C:/Alpha.exe"),
                "AlphaClass",
                "DISPLAY1",
            )),
            new_managed_window(window_info(
                2,
                "Beta",
                "app:beta",
                "Beta",
                Some("C:/Beta.exe"),
                "BetaClass",
                "DISPLAY1",
            )),
        ];

        let outcome = reconcile_managed_windows(
            &mut windows,
            vec![
                window_info(
                    2,
                    "Beta renamed",
                    "app:beta",
                    "Beta",
                    Some("C:/Beta.exe"),
                    "BetaClass",
                    "DISPLAY2",
                ),
                window_info(
                    3,
                    "Gamma",
                    "app:gamma",
                    "Gamma",
                    Some("C:/Gamma.exe"),
                    "GammaClass",
                    "DISPLAY1",
                ),
            ],
        );

        assert!(outcome.changed);
        assert_eq!(outcome.removed, 1);
        assert_eq!(outcome.added, 1);
        assert_eq!(outcome.metadata_updated, 1);
        assert_eq!(outcome.icon_invalidations, Vec::<String>::new());
        assert_eq!(windows[0].info.hwnd.0 as isize, 2);
        assert_eq!(windows[0].info.title, "Beta renamed");
        assert_eq!(windows[1].info.hwnd.0 as isize, 3);
    }

    #[test]
    fn reconcile_invalidates_icons_only_for_app_or_path_changes() {
        let mut windows = vec![new_managed_window(window_info(
            1,
            "Alpha",
            "app:alpha",
            "Alpha",
            Some("C:/Alpha.exe"),
            "AlphaClass",
            "DISPLAY1",
        ))];
        windows[0].preview.cached_icon = Some(slint::Image::default());

        let outcome = reconcile_managed_windows(
            &mut windows,
            vec![window_info(
                1,
                "Alpha",
                "app:alpha-renamed",
                "Alpha",
                Some("D:/Alpha.exe"),
                "AlphaClass",
                "DISPLAY1",
            )],
        );

        assert_eq!(
            outcome.icon_invalidations,
            vec!["app:alpha".to_owned(), "app:alpha-renamed".to_owned()]
        );
        assert!(windows[0].preview.cached_icon.is_none());
    }

    #[test]
    fn reconcile_preserves_runtime_state_for_unchanged_and_reordered_discovery() {
        let info = window_info(
            1,
            "Alpha",
            "app:alpha",
            "Alpha",
            Some("C:/Alpha.exe"),
            "AlphaClass",
            "DISPLAY1",
        );
        let mut second = info.clone();
        second.hwnd = HWND(2 as *mut c_void);
        let mut windows = vec![
            new_managed_window(info.clone()),
            new_managed_window(second.clone()),
        ];
        let destination = RECT {
            left: 10,
            top: 20,
            right: 200,
            bottom: 100,
        };
        windows[0].target_rect = destination;
        windows[0].preview.last_thumb_dest = Some(destination);
        windows[0].preview.cached_icon = Some(slint::Image::default());

        let outcome = reconcile_managed_windows(&mut windows, vec![info.clone(), second.clone()]);

        assert!(!outcome.changed);
        assert_eq!(outcome, ReconcileOutcome::default());
        assert_eq!(windows[0].target_rect, destination);
        assert!(windows[0].preview.cached_icon.is_some());

        let outcome = reconcile_managed_windows(&mut windows, vec![second, info]);

        assert_eq!(
            outcome,
            ReconcileOutcome {
                changed: true,
                ..ReconcileOutcome::default()
            }
        );
        assert_eq!(windows[0].info.hwnd.0 as usize, 2);
        assert_eq!(windows[1].info.hwnd.0 as usize, 1);
        assert_eq!(windows[1].target_rect, destination);
        assert_eq!(windows[1].preview.last_thumb_dest, Some(destination));
        assert!(windows[1].preview.cached_icon.is_some());
    }
}
