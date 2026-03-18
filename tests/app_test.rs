use mikurabe::app::{App, ClickTarget};
use mikurabe::types::*;

fn make_test_files() -> Vec<FileDiff> {
    vec![
        FileDiff {
            old_path: Some("src/main.rs".to_string()),
            new_path: "src/main.rs".to_string(),
            kind: FileChangeKind::Modified,
            hunks: vec![Hunk {
                old_start: 1, old_count: 5, new_start: 1, new_count: 6,
                header: "@@ -1,5 +1,6 @@".to_string(),
                lines: vec![
                    DiffLine { kind: DiffLineKind::Context, content: "use std::io;".to_string(), old_lineno: Some(1), new_lineno: Some(1) },
                    DiffLine { kind: DiffLineKind::Remove, content: "use old;".to_string(), old_lineno: Some(2), new_lineno: None },
                    DiffLine { kind: DiffLineKind::Add, content: "use new;".to_string(), old_lineno: None, new_lineno: Some(2) },
                    DiffLine { kind: DiffLineKind::Add, content: "use extra;".to_string(), old_lineno: None, new_lineno: Some(3) },
                    DiffLine { kind: DiffLineKind::Context, content: "".to_string(), old_lineno: Some(3), new_lineno: Some(4) },
                    DiffLine { kind: DiffLineKind::Context, content: "fn main() {".to_string(), old_lineno: Some(4), new_lineno: Some(5) },
                ],
            }],
            additions: 2,
            deletions: 1,
        },
        FileDiff {
            old_path: None,
            new_path: "src/lib.rs".to_string(),
            kind: FileChangeKind::Added,
            hunks: vec![Hunk {
                old_start: 0, old_count: 0, new_start: 1, new_count: 3,
                header: "@@ -0,0 +1,3 @@".to_string(),
                lines: vec![
                    DiffLine { kind: DiffLineKind::Add, content: "pub fn add(a: i32, b: i32) -> i32 {".to_string(), old_lineno: None, new_lineno: Some(1) },
                    DiffLine { kind: DiffLineKind::Add, content: "    a + b".to_string(), old_lineno: None, new_lineno: Some(2) },
                    DiffLine { kind: DiffLineKind::Add, content: "}".to_string(), old_lineno: None, new_lineno: Some(3) },
                ],
            }],
            additions: 3,
            deletions: 0,
        },
    ]
}

#[test]
fn test_new_app() {
    let app = App::new(make_test_files(), "feature".to_string(), "master".to_string());
    assert_eq!(app.scroll_offset(), 0);
    assert_eq!(app.current_file(), 0);
    assert_eq!(app.viewed_count(), 0);
    assert_eq!(app.file_count(), 2);
    assert!(!app.file_map_open());
}

#[test]
fn test_rendered_line_count() {
    let app = App::new(make_test_files(), "feature".to_string(), "master".to_string());
    // File 0: 1 header + 1 hunk header + 6 lines = 8
    // File 1: 1 header + 1 hunk header + 3 lines = 5
    // Total: 13
    assert_eq!(app.total_rendered_lines(), 13);
}

#[test]
fn test_toggle_viewed() {
    let mut app = App::new(make_test_files(), "feature".to_string(), "master".to_string());
    app.toggle_viewed(0);
    assert_eq!(app.viewed_count(), 1);
    assert!(app.is_viewed(0));
    // Collapsed: file 0 = 1 line, file 1 = 5 lines = 6
    assert_eq!(app.total_rendered_lines(), 6);
    // Toggle back
    app.toggle_viewed(0);
    assert_eq!(app.viewed_count(), 0);
    assert!(!app.is_viewed(0));
    assert_eq!(app.total_rendered_lines(), 13);
}

#[test]
fn test_scroll_down_and_up() {
    let mut app = App::new(make_test_files(), "feature".to_string(), "master".to_string());
    app.scroll_down(3);
    assert_eq!(app.scroll_offset(), 3);
    app.scroll_up(2);
    assert_eq!(app.scroll_offset(), 1);
    // Can't scroll past 0
    app.scroll_up(100);
    assert_eq!(app.scroll_offset(), 0);
}

#[test]
fn test_jump_to_file() {
    let app = App::new(make_test_files(), "feature".to_string(), "master".to_string());
    // File 1 starts after file 0's header (1) + hunk_header (1) + 6 lines = 8
    assert_eq!(app.file_start_line(1), 8);
}

#[test]
fn test_scroll_adjusts_on_viewed_above_viewport() {
    let mut app = App::new(make_test_files(), "feature".to_string(), "master".to_string());
    // Scroll to file 1 (line 8)
    app.scroll_down(8);
    assert_eq!(app.scroll_offset(), 8);
    // Mark file 0 as viewed (above viewport)
    // File 0 was 8 lines, now 1 line = removed 7 lines
    app.toggle_viewed(0);
    // scroll_offset should be adjusted: 8 - 7 = 1
    assert_eq!(app.scroll_offset(), 1);
}

#[test]
fn test_file_map_toggle() {
    let mut app = App::new(make_test_files(), "feature".to_string(), "master".to_string());
    assert!(!app.file_map_open());
    app.toggle_file_map();
    assert!(app.file_map_open());
    app.toggle_file_map();
    assert!(!app.file_map_open());
}

#[test]
fn test_file_map_navigation() {
    let mut app = App::new(make_test_files(), "feature".to_string(), "master".to_string());
    app.toggle_file_map();
    assert_eq!(app.file_map_selected(), 0);
    app.file_map_down();
    assert_eq!(app.file_map_selected(), 1);
    // Can't go past last file
    app.file_map_down();
    assert_eq!(app.file_map_selected(), 1);
    app.file_map_up();
    assert_eq!(app.file_map_selected(), 0);
}

#[test]
fn test_element_at_row_file_header() {
    let app = App::new(make_test_files(), "feature".to_string(), "master".to_string());
    // Row 0 = file 0 header
    assert_eq!(app.element_at_row(0), ClickTarget::FileHeader(0));
    // Row 8 = file 1 header (file 0: 1 header + 1 hunk header + 6 lines = 8)
    assert_eq!(app.element_at_row(8), ClickTarget::FileHeader(1));
}

#[test]
fn test_element_at_row_diff_content() {
    let app = App::new(make_test_files(), "feature".to_string(), "master".to_string());
    // Row 1 = hunk header of file 0 -> DiffContent
    assert_eq!(app.element_at_row(1), ClickTarget::DiffContent(0));
    // Row 5 = diff line in file 0 -> DiffContent
    assert_eq!(app.element_at_row(5), ClickTarget::DiffContent(0));
}

#[test]
fn test_element_at_row_past_end() {
    let app = App::new(make_test_files(), "feature".to_string(), "master".to_string());
    assert_eq!(app.element_at_row(100), ClickTarget::None);
}

#[test]
fn test_element_at_row_collapsed_file() {
    let mut app = App::new(make_test_files(), "feature".to_string(), "master".to_string());
    app.toggle_viewed(0);
    // File 0 is now 1 line (collapsed), so row 0 = file 0 header
    assert_eq!(app.element_at_row(0), ClickTarget::FileHeader(0));
    // Row 1 = file 1 header
    assert_eq!(app.element_at_row(1), ClickTarget::FileHeader(1));
}
