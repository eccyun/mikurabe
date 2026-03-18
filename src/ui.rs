use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Gauge, List, ListItem, Paragraph};

use crate::app::App;
use crate::highlight::Highlighter;
use crate::types::*;

pub fn draw(f: &mut Frame, app: &App, highlighter: &Highlighter) {
    let area = f.area();

    // Narrow terminal warning
    if area.width < 40 {
        let warning = Paragraph::new(" Terminal too narrow (< 40 cols)")
            .style(Style::default().fg(Color::Yellow).bg(Color::DarkGray));
        f.render_widget(warning, Rect::new(0, 0, area.width, 1));
    }

    let layout = Layout::vertical([
        Constraint::Length(1),  // top status bar
        Constraint::Min(1),    // diff content
        Constraint::Length(1),  // bottom status bar
    ]).split(area);

    draw_top_bar(f, app, layout[0]);
    draw_diff_stream(f, app, highlighter, layout[1]);
    draw_bottom_bar(f, app, layout[2]);

    if app.file_map_open() {
        draw_file_map_overlay(f, app, area);
    }
}

fn draw_top_bar(f: &mut Frame, app: &App, area: Rect) {
    let viewed = app.viewed_count();
    let total = app.file_count();
    let text = format!(
        " {} \u{2190} {}  {}/{} \u{2713}",
        app.branch_name(), app.base_branch(), viewed, total
    );
    let bar = Paragraph::new(text)
        .style(Style::default().fg(Color::White).bg(Color::Rgb(168, 85, 247)));
    f.render_widget(bar, area);
}

fn draw_bottom_bar(f: &mut Frame, app: &App, area: Rect) {
    let viewed = app.viewed_count();
    let total = app.file_count();
    let keys = if app.file_map_open() {
        "Esc:close \u{2191}\u{2193}:select Enter:jump v:viewed"
    } else {
        "j/k:scroll v:viewed n/N:file Tab:map q:quit"
    };
    let text = format!(" {}  {}/{} \u{2713}", keys, viewed, total);
    let bar = Paragraph::new(text)
        .style(Style::default().fg(Color::Gray).bg(Color::DarkGray));
    f.render_widget(bar, area);
}

fn draw_diff_stream(f: &mut Frame, app: &App, highlighter: &Highlighter, area: Rect) {
    let mut lines: Vec<Line<'static>> = Vec::new();

    for (idx, file) in app.files().iter().enumerate() {
        if app.is_viewed(idx) {
            // Collapsed row
            let line = Line::from(vec![
                Span::styled(" \u{2713} ", Style::default().fg(Color::Green)),
                Span::styled(
                    format!("{:<30} ", file.new_path),
                    Style::default().fg(Color::DarkGray),
                ),
                Span::styled(
                    format!("+{} -{}", file.additions, file.deletions),
                    Style::default().fg(Color::DarkGray),
                ),
                Span::styled("  \u{25b8}", Style::default().fg(Color::DarkGray)),
            ]);
            lines.push(line);
        } else {
            // File header
            let is_current = app.current_file() == idx;
            let header_style = if is_current {
                Style::default().fg(Color::Rgb(224, 208, 255)).bg(Color::Rgb(42, 26, 78))
            } else {
                Style::default().fg(Color::Gray).bg(Color::Rgb(42, 26, 78))
            };
            let header = Line::from(vec![
                Span::styled(format!(" {} ", file.new_path), header_style.add_modifier(Modifier::BOLD)),
                Span::styled(
                    format!(" +{} -{}", file.additions, file.deletions),
                    header_style,
                ),
                if is_current {
                    Span::styled("  [v]", Style::default().fg(Color::Rgb(168, 85, 247)).bg(Color::Rgb(42, 26, 78)))
                } else {
                    Span::raw("")
                },
            ]);
            lines.push(header);

            // Hunks
            for hunk in &file.hunks {
                // Hunk header
                lines.push(Line::styled(
                    format!(" {}", hunk.header),
                    Style::default().fg(Color::DarkGray),
                ));

                // Diff lines
                for diff_line in &hunk.lines {
                    let prefix = match diff_line.kind {
                        DiffLineKind::Add => "+",
                        DiffLineKind::Remove => "-",
                        DiffLineKind::Context => " ",
                    };
                    let full_content = format!("{}{}", prefix, diff_line.content);
                    let highlighted = highlighter.highlight_line(
                        &file.new_path,
                        &full_content,
                        diff_line.kind,
                    );
                    lines.push(highlighted);
                }
            }
        }
    }

    // Apply scroll offset
    let visible_lines: Vec<Line<'static>> = lines
        .into_iter()
        .skip(app.scroll_offset())
        .take(area.height as usize)
        .collect();

    let paragraph = Paragraph::new(visible_lines);
    f.render_widget(paragraph, area);
}

fn draw_file_map_overlay(f: &mut Frame, app: &App, area: Rect) {
    let overlay_width = area.width.saturating_sub(4).min(50);
    let overlay_height = (app.file_count() as u16 + 5).min(area.height.saturating_sub(4));
    let x = (area.width.saturating_sub(overlay_width)) / 2;
    let y = (area.height.saturating_sub(overlay_height)) / 2;
    let overlay_area = Rect::new(x, y, overlay_width, overlay_height);

    f.render_widget(Clear, overlay_area);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(168, 85, 247)))
        .title(" FILE MAP ");

    let inner = block.inner(overlay_area);
    f.render_widget(block, overlay_area);

    // File list
    let files_area = Rect::new(inner.x, inner.y, inner.width, inner.height.saturating_sub(2));
    let items: Vec<ListItem<'static>> = app.files().iter().enumerate().map(|(idx, file)| {
        let is_selected = idx == app.file_map_selected();
        let is_viewed = app.is_viewed(idx);

        let prefix = if is_viewed { "\u{2713}" } else if is_selected { "\u{25b8}" } else { " " };
        let text = format!(
            " {} {:<25} +{:<3} -{:<3}",
            prefix, file.new_path, file.additions, file.deletions
        );

        let style = if is_selected {
            Style::default().fg(Color::White).bg(Color::Rgb(168, 85, 247))
        } else if is_viewed {
            Style::default().fg(Color::Green)
        } else {
            Style::default().fg(Color::Gray)
        };

        ListItem::new(Line::styled(text, style))
    }).collect();

    let list = List::new(items);
    f.render_widget(list, files_area);

    // Progress bar
    let progress_area = Rect::new(inner.x, inner.y + inner.height.saturating_sub(1), inner.width, 1);
    let ratio = if app.file_count() > 0 {
        app.viewed_count() as f64 / app.file_count() as f64
    } else {
        0.0
    };
    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(Color::Green).bg(Color::DarkGray))
        .ratio(ratio)
        .label(format!("{}% reviewed", (ratio * 100.0) as u16));
    f.render_widget(gauge, progress_area);
}
