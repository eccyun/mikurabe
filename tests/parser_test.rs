use mikurabe::parser::parse_diff;
use mikurabe::types::*;

#[test]
fn test_parse_simple_diff() {
    let input = include_str!("fixtures/simple.diff");
    let files = parse_diff(input);

    assert_eq!(files.len(), 2);

    // First file: modified
    assert_eq!(files[0].new_path, "src/main.rs");
    assert_eq!(files[0].kind, FileChangeKind::Modified);
    assert_eq!(files[0].additions, 2);
    assert_eq!(files[0].deletions, 1);
    assert_eq!(files[0].hunks.len(), 1);

    let hunk = &files[0].hunks[0];
    assert_eq!(hunk.old_start, 1);
    assert_eq!(hunk.old_count, 5);
    assert_eq!(hunk.new_start, 1);
    assert_eq!(hunk.new_count, 6);

    // Check line numbers
    let lines = &hunk.lines;
    // " use std::io;" -> context, old=1, new=1
    assert_eq!(lines[0].kind, DiffLineKind::Context);
    assert_eq!(lines[0].old_lineno, Some(1));
    assert_eq!(lines[0].new_lineno, Some(1));
    // "-use old_mod::parse;" -> remove, old=2, new=None
    assert_eq!(lines[1].kind, DiffLineKind::Remove);
    assert_eq!(lines[1].old_lineno, Some(2));
    assert_eq!(lines[1].new_lineno, None);
    // "+use new_mod::parse;" -> add, old=None, new=2
    assert_eq!(lines[2].kind, DiffLineKind::Add);
    assert_eq!(lines[2].old_lineno, None);
    assert_eq!(lines[2].new_lineno, Some(2));

    // Second file: added
    assert_eq!(files[1].new_path, "src/lib.rs");
    assert_eq!(files[1].kind, FileChangeKind::Added);
    assert_eq!(files[1].additions, 3);
    assert_eq!(files[1].deletions, 0);
}

#[test]
fn test_parse_rename_diff() {
    let input = include_str!("fixtures/rename.diff");
    let files = parse_diff(input);

    assert_eq!(files.len(), 1);
    assert_eq!(files[0].kind, FileChangeKind::Renamed);
    assert_eq!(files[0].old_path, Some("old_name.rs".to_string()));
    assert_eq!(files[0].new_path, "new_name.rs");
}

#[test]
fn test_parse_binary_diff() {
    let input = include_str!("fixtures/binary.diff");
    let files = parse_diff(input);

    assert_eq!(files.len(), 1);
    assert_eq!(files[0].kind, FileChangeKind::Binary);
    assert_eq!(files[0].new_path, "image.png");
    assert!(files[0].hunks.is_empty());
}

#[test]
fn test_parse_delete_diff() {
    let input = include_str!("fixtures/delete.diff");
    let files = parse_diff(input);

    assert_eq!(files.len(), 1);
    assert_eq!(files[0].kind, FileChangeKind::Deleted);
    assert_eq!(files[0].new_path, "removed.rs");
    assert_eq!(files[0].deletions, 5);
}

#[test]
fn test_parse_empty_input() {
    let files = parse_diff("");
    assert!(files.is_empty());
}
