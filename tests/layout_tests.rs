//! Integration tests for the Panopticon layout engine.

use std::collections::HashSet;

use panopticon::layout::{
    apply_separator_drag, compute_layout, compute_layout_custom, AspectHint, LayoutCustomization,
    LayoutType, ScrollDirection,
};
use windows::Win32::Foundation::RECT;

// ── Helpers ──────────────────────────────────────────────────

fn area(w: i32, h: i32) -> RECT {
    RECT {
        left: 0,
        top: 0,
        right: w,
        bottom: h,
    }
}

fn uniform_aspects(count: usize) -> Vec<AspectHint> {
    vec![
        AspectHint {
            width: 1920.0,
            height: 1080.0,
        };
        count
    ]
}

const ALL_LAYOUTS: [LayoutType; 7] = [
    LayoutType::Grid,
    LayoutType::Mosaic,
    LayoutType::Bento,
    LayoutType::Fibonacci,
    LayoutType::Columns,
    LayoutType::Row,
    LayoutType::Column,
];

/// Layouts where all rects are guaranteed to stay within the provided area.
const BOUNDED_LAYOUTS: [LayoutType; 5] = [
    LayoutType::Grid,
    LayoutType::Mosaic,
    LayoutType::Bento,
    LayoutType::Fibonacci,
    LayoutType::Columns,
];

// ── Zero windows ─────────────────────────────────────────────

#[test]
fn all_layouts_return_empty_for_zero_windows() {
    for layout in ALL_LAYOUTS {
        let rects = compute_layout(layout, area(1280, 720), 0, &[]);
        assert!(
            rects.is_empty(),
            "{layout:?} should return empty vec for 0 windows"
        );
    }
}

// ── Correct count ────────────────────────────────────────────

#[test]
fn all_layouts_return_correct_count() {
    for count in [1, 2, 3, 5, 8, 13, 20] {
        let aspects = uniform_aspects(count);
        for layout in ALL_LAYOUTS {
            let rects = compute_layout(layout, area(1280, 720), count, &aspects);
            assert_eq!(
                rects.len(),
                count,
                "{layout:?} with {count} windows should return {count} rects"
            );
        }
    }
}

// ── Rects within bounds ──────────────────────────────────────

#[test]
fn rects_stay_within_area() {
    let a = area(1920, 1080);
    let aspects = uniform_aspects(9);
    for layout in BOUNDED_LAYOUTS {
        let rects = compute_layout(layout, a, 9, &aspects);
        for (i, r) in rects.iter().enumerate() {
            assert!(
                r.left >= a.left && r.top >= a.top && r.right <= a.right && r.bottom <= a.bottom,
                "{layout:?} rect {i} ({r:?}) is out of bounds ({a:?})"
            );
        }
    }
}

// ── Non-degenerate rects ─────────────────────────────────────

#[test]
fn rects_have_positive_dimensions() {
    let aspects = uniform_aspects(6);
    for layout in ALL_LAYOUTS {
        let rects = compute_layout(layout, area(1280, 720), 6, &aspects);
        for (i, r) in rects.iter().enumerate() {
            assert!(
                r.right > r.left && r.bottom > r.top,
                "{layout:?} rect {i} has non-positive dimensions: {r:?}"
            );
        }
    }
}

// ── Layout cycling ───────────────────────────────────────────

#[test]
fn layout_next_cycles_through_all_variants() {
    let mut layout = LayoutType::Grid;
    let mut seen = Vec::new();
    for _ in 0..8 {
        seen.push(layout);
        layout = layout.next();
    }
    // After 7 steps we should be back to Grid.
    assert_eq!(seen[0], seen[7]);
    // All intermediate variants should be distinct.
    let distinct: HashSet<_> = seen[..7].iter().collect();
    assert_eq!(distinct.len(), 7);
}

// ── Aspect-ratio edge case ───────────────────────────────────

#[test]
fn aspect_ratio_handles_zero_height() {
    let hint = AspectHint {
        width: 1920.0,
        height: 0.0,
    };
    assert!((hint.ratio() - 1.0).abs() < f64::EPSILON);
}

// ── Layout labels ────────────────────────────────────────────

#[test]
fn layout_labels_are_non_empty() {
    for layout in ALL_LAYOUTS {
        assert_ne!(layout.label(), "", "{layout:?} has empty label");
    }
}

// ── Small area stress test ───────────────────────────────────

#[test]
fn layouts_handle_very_small_area() {
    let tiny = area(20, 20);
    let aspects = uniform_aspects(4);
    for layout in ALL_LAYOUTS {
        // Should not panic.
        let rects = compute_layout(layout, tiny, 4, &aspects);
        assert_eq!(rects.len(), 4, "{layout:?} should still return 4 rects");
    }
}

// ── Row / Column layout tests ────────────────────────────────

#[test]
fn row_layout_extends_beyond_area_when_content_overflows() {
    let a = area(800, 600);
    let aspects = uniform_aspects(10);
    let rects = compute_layout(LayoutType::Row, a, 10, &aspects);
    assert_eq!(rects.len(), 10);
    // With 10 landscape windows the total width should exceed 800.
    let max_right = rects.iter().map(|r| r.right).max().unwrap();
    assert!(max_right > a.right, "Row should overflow horizontally");
}

#[test]
fn column_layout_extends_beyond_area_when_content_overflows() {
    let a = area(800, 600);
    let aspects = uniform_aspects(10);
    let rects = compute_layout(LayoutType::Column, a, 10, &aspects);
    assert_eq!(rects.len(), 10);
    // With 10 wide windows, total height should exceed 600.
    let max_bottom = rects.iter().map(|r| r.bottom).max().unwrap();
    assert!(max_bottom > a.bottom, "Column should overflow vertically");
}

#[test]
fn row_layout_fits_single_window() {
    let a = area(1280, 720);
    let aspects = uniform_aspects(1);
    let rects = compute_layout(LayoutType::Row, a, 1, &aspects);
    assert_eq!(rects.len(), 1);
    // Single window should fill the area (accounting for padding).
    assert!(rects[0].right <= a.right);
}

#[test]
fn column_layout_fits_single_window() {
    let a = area(1280, 720);
    let aspects = uniform_aspects(1);
    let rects = compute_layout(LayoutType::Column, a, 1, &aspects);
    assert_eq!(rects.len(), 1);
    assert!(rects[0].bottom <= a.bottom);
}

// ── Docked Row / Column wrap tests ───────────────────────────

#[test]
fn docked_row_wraps_into_multiple_rows_and_scrolls_vertically() {
    // 1920x120 top dock: 10 landscape windows should wrap to multiple rows.
    let a = area(1920, 120);
    let aspects = uniform_aspects(10);
    let result = compute_layout_custom(LayoutType::Row, a, 10, &aspects, true, None);

    assert_eq!(result.rects.len(), 10);
    assert!(result.rows > 1, "docked Row should produce multiple rows");
    assert!(
        result.cols * result.rows >= 10,
        "grid should cover all windows"
    );

    // Every rect should fit horizontally within the dock strip.
    for (i, r) in result.rects.iter().enumerate() {
        assert!(
            r.left >= a.left && r.right <= a.right,
            "rect {i} ({r:?}) overflows horizontally"
        );
    }

    // Content extends downward for vertical scrolling.
    let max_bottom = result.rects.iter().map(|r| r.bottom).max().unwrap();
    assert!(
        max_bottom > a.bottom,
        "docked Row should overflow vertically"
    );

    // Only horizontal separators between rows.
    assert!(
        result.separators.iter().all(|s| s.horizontal),
        "docked Row should only emit horizontal separators"
    );
    assert_eq!(result.separators.len(), result.rows - 1);
}

#[test]
fn docked_column_wraps_into_multiple_columns_and_scrolls_horizontally() {
    // 180x600 side dock: 10 landscape windows do not fit vertically, so they
    // wrap to multiple columns and scroll horizontally.
    let a = area(180, 600);
    let aspects = uniform_aspects(10);
    let result = compute_layout_custom(LayoutType::Column, a, 10, &aspects, true, None);

    assert_eq!(result.rects.len(), 10);
    assert!(
        result.cols > 1,
        "docked Column should produce multiple columns"
    );
    assert!(
        result.cols * result.rows >= 10,
        "grid should cover all windows"
    );

    // Every rect should fit vertically within the dock strip.
    for (i, r) in result.rects.iter().enumerate() {
        assert!(
            r.top >= a.top && r.bottom <= a.bottom,
            "rect {i} ({r:?}) overflows vertically"
        );
    }

    // Content extends sideways for horizontal scrolling.
    let max_right = result.rects.iter().map(|r| r.right).max().unwrap();
    assert!(
        max_right > a.right,
        "docked Column should overflow horizontally"
    );

    // Only vertical separators between columns.
    assert!(
        result.separators.iter().all(|s| !s.horizontal),
        "docked Column should only emit vertical separators"
    );
    assert_eq!(result.separators.len(), result.cols - 1);
}

#[test]
fn docked_row_scroll_direction_is_vertical() {
    assert_eq!(
        LayoutType::Row.scroll_direction_for(true),
        ScrollDirection::Vertical
    );
}

#[test]
fn docked_column_scroll_direction_is_horizontal() {
    assert_eq!(
        LayoutType::Column.scroll_direction_for(true),
        ScrollDirection::Horizontal
    );
}

// ── Mixed aspect ratios ──────────────────────────────────────

#[test]
fn mosaic_handles_mixed_aspects() {
    let aspects = vec![
        AspectHint {
            width: 1920.0,
            height: 1080.0,
        },
        AspectHint {
            width: 1080.0,
            height: 1920.0,
        },
        AspectHint {
            width: 800.0,
            height: 600.0,
        },
        AspectHint {
            width: 600.0,
            height: 800.0,
        },
    ];
    let rects = compute_layout(LayoutType::Mosaic, area(1280, 720), 4, &aspects);
    assert_eq!(rects.len(), 4);
    for r in &rects {
        assert!(r.right > r.left && r.bottom > r.top);
    }
}

#[test]
fn grid_custom_ratios_resize_cells_and_emit_separators() {
    let custom = LayoutCustomization {
        col_ratios: vec![0.75, 0.25],
        row_ratios: vec![0.25, 0.75],
    };

    let result = compute_layout_custom(
        LayoutType::Grid,
        area(1_000, 600),
        4,
        &uniform_aspects(4),
        false,
        Some(&custom),
    );

    assert_eq!(result.rects.len(), 4);
    assert_eq!(result.separators.len(), 2);

    let left_width = result.rects[0].right - result.rects[0].left;
    let right_width = result.rects[1].right - result.rects[1].left;
    let top_height = result.rects[0].bottom - result.rects[0].top;
    let bottom_height = result.rects[2].bottom - result.rects[2].top;

    assert!(
        left_width > right_width,
        "custom column ratio should widen left column"
    );
    assert!(
        bottom_height > top_height,
        "custom row ratio should enlarge bottom row"
    );
}

#[test]
fn invalid_custom_ratios_fall_back_to_default_distribution() {
    let default_rects = compute_layout(LayoutType::Grid, area(1_000, 600), 4, &uniform_aspects(4));
    let invalid = LayoutCustomization {
        col_ratios: vec![f64::NAN, 1.0],
        row_ratios: vec![0.0, -2.0],
    };

    let result = compute_layout_custom(
        LayoutType::Grid,
        area(1_000, 600),
        4,
        &uniform_aspects(4),
        false,
        Some(&invalid),
    );

    assert_eq!(result.rects, default_rects);
}

#[test]
fn separator_drag_clamps_and_preserves_total_ratio() {
    let mut ratios = vec![0.5, 0.5];

    apply_separator_drag(&mut ratios, 0, 0.9, 0.2);

    let total: f64 = ratios.iter().sum();
    assert!((total - 1.0).abs() < 1e-9);
    assert!((ratios[0] - 0.8).abs() < 1e-9);
    assert!((ratios[1] - 0.2).abs() < 1e-9);
}

#[test]
fn grid_incomplete_last_row_clips_separator_extents() {
    // 3 windows → 2×2 grid with an empty bottom-right cell.
    // The vertical separator must not extend into the empty cell's area,
    // and the horizontal separator must not extend past the last cell's right edge.
    let result = compute_layout_custom(
        LayoutType::Grid,
        area(1_000, 600),
        3,
        &uniform_aspects(3),
        false,
        None,
    );
    assert_eq!(result.rects.len(), 3);
    assert_eq!(result.separators.len(), 2);

    let vert = result
        .separators
        .iter()
        .find(|s| !s.horizontal)
        .expect("expected vertical separator");
    let horiz = result
        .separators
        .iter()
        .find(|s| s.horizontal)
        .expect("expected horizontal separator");

    // Vertical handle should stop at the row boundary (y=300), not extend to the bottom.
    assert_eq!(vert.extent_start, 0, "vert extent_start");
    assert_eq!(
        vert.extent_end, 300,
        "vert extent_end should stop before empty bottom-right cell"
    );

    // Horizontal handle should stop at the mid-point (x=500), not extend to the right edge.
    assert_eq!(horiz.extent_start, 0, "horiz extent_start");
    assert_eq!(
        horiz.extent_end, 500,
        "horiz extent_end should stop where last row has no more cells"
    );
}

#[test]
fn grid_full_grid_keeps_full_separator_extents() {
    // 4 windows → 2×2 complete grid – no clipping should occur.
    let result = compute_layout_custom(
        LayoutType::Grid,
        area(1_000, 600),
        4,
        &uniform_aspects(4),
        false,
        None,
    );
    assert_eq!(result.separators.len(), 2);

    let vert = result
        .separators
        .iter()
        .find(|s| !s.horizontal)
        .expect("expected vertical separator");
    let horiz = result
        .separators
        .iter()
        .find(|s| s.horizontal)
        .expect("expected horizontal separator");

    assert_eq!(vert.extent_start, 0);
    assert_eq!(
        vert.extent_end, 600,
        "full grid: vert should span full height"
    );
    assert_eq!(horiz.extent_start, 0);
    assert_eq!(
        horiz.extent_end, 1_000,
        "full grid: horiz should span full width"
    );
}

#[test]
fn grouped_drag_survives_more_cells_than_the_minimum_fraction_allows() {
    let mut ratios = vec![1.0 / 64.0; 64];
    panopticon::layout::apply_separator_drag_grouped(&mut ratios, 10, 0.5, 0.03);

    assert!(ratios.iter().all(|ratio| ratio.is_finite() && *ratio > 0.0));
    assert!((ratios.iter().sum::<f64>() - 1.0).abs() < 1e-9);
}

#[test]
fn drag_survives_tiny_or_non_finite_persisted_ratios() {
    let mut tiny = vec![0.01, 0.01, 0.98];
    apply_separator_drag(&mut tiny, 0, 0.2, 0.03);
    assert!(tiny.iter().all(|ratio| ratio.is_finite() && *ratio >= 0.0));
    assert!((tiny.iter().sum::<f64>() - 1.0).abs() < 1e-9);

    let mut corrupt = vec![f64::NAN, 0.5];
    apply_separator_drag(&mut corrupt, 0, 0.1, 0.03);
    panopticon::layout::apply_separator_drag_grouped(&mut corrupt, 0, 0.1, 0.03);
    assert!(corrupt[0].is_nan());
}
