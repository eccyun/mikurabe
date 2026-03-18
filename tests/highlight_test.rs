use mikurabe::highlight::Highlighter;
use mikurabe::types::DiffLineKind;

#[test]
fn test_highlight_rust_line_returns_non_empty_spans() {
    let h = Highlighter::new();
    let line = h.highlight_line("test.rs", "+fn main() {}", DiffLineKind::Add);
    assert!(!line.spans.is_empty(), "Expected non-empty spans for Rust code");
}

#[test]
fn test_highlight_unknown_extension_uses_plain_text() {
    let h = Highlighter::new();
    let line = h.highlight_line("file.xyz123", " hello world", DiffLineKind::Context);
    assert!(!line.spans.is_empty(), "Expected non-empty spans for plain text");
}

#[test]
fn test_highlight_add_line_has_green_background() {
    let h = Highlighter::new();
    let line = h.highlight_line("test.rs", "+let x = 1;", DiffLineKind::Add);
    let has_bg = line.spans.iter().any(|s| {
        matches!(s.style.bg, Some(ratatui::style::Color::Rgb(20, 60, 20)))
    });
    assert!(has_bg, "Add lines should have green background");
}
