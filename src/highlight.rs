use syntect::highlighting::{ThemeSet, Style};
use syntect::parsing::SyntaxSet;
use syntect::easy::HighlightLines;
use ratatui::style::{Color, Style as RatStyle};
use ratatui::text::{Span, Line};

use crate::types::*;

pub struct Highlighter {
    syntax_set: SyntaxSet,
    theme_set: ThemeSet,
}

impl Default for Highlighter {
    fn default() -> Self {
        Self::new()
    }
}

impl Highlighter {
    pub fn new() -> Self {
        Self {
            syntax_set: SyntaxSet::load_defaults_newlines(),
            theme_set: ThemeSet::load_defaults(),
        }
    }

    /// Highlight a single diff line, returning a ratatui Line with styled spans.
    /// The `path` is used to determine the syntax (by file extension).
    pub fn highlight_line(&self, path: &str, content: &str, line_kind: DiffLineKind) -> Line<'static> {
        let bg = match line_kind {
            DiffLineKind::Add => Color::Rgb(20, 60, 20),
            DiffLineKind::Remove => Color::Rgb(60, 20, 20),
            DiffLineKind::Context => Color::Reset,
        };

        let syntax = self.syntax_set
            .find_syntax_for_file(path)
            .ok()
            .flatten()
            .unwrap_or_else(|| self.syntax_set.find_syntax_plain_text());

        let theme = &self.theme_set.themes["base16-ocean.dark"];
        let mut h = HighlightLines::new(syntax, theme);

        let regions = h.highlight_line(content, &self.syntax_set)
            .unwrap_or_default();

        let spans: Vec<Span<'static>> = regions
            .into_iter()
            .map(|(style, text)| {
                let fg = syntect_to_ratatui_color(style);
                Span::styled(
                    text.to_string(),
                    RatStyle::default().fg(fg).bg(bg),
                )
            })
            .collect();

        Line::from(spans)
    }
}

fn syntect_to_ratatui_color(style: Style) -> Color {
    Color::Rgb(
        style.foreground.r,
        style.foreground.g,
        style.foreground.b,
    )
}
