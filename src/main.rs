mod app;
mod git;
mod highlight;
mod parser;
mod types;
mod ui;

use std::io;
use std::panic;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, MouseEventKind, EnableMouseCapture, DisableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::prelude::*;

use app::App;
use highlight::Highlighter;

fn main() {
    // Install panic hook to restore terminal
    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        let _ = restore_terminal();
        original_hook(panic_info);
    }));

    if let Err(e) = run() {
        eprintln!("mikurabe: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    // Detect base branch and get diff
    let base_branch = git::detect_base_branch().map_err(|e| e.to_string())?;
    let branch_name = git::current_branch().map_err(|e| e.to_string())?;
    let diff_text = git::get_diff(&base_branch).map_err(|e| e.to_string())?;

    // Parse diff
    let files = parser::parse_diff(&diff_text);
    if files.is_empty() {
        println!("No changes between {} and {}", branch_name, base_branch);
        return Ok(());
    }

    // Init app
    let mut app = App::new(files, branch_name, base_branch);
    let highlighter = Highlighter::new();

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Event loop
    loop {
        terminal.draw(|f| ui::draw(f, &app, &highlighter))?;

        match event::read()? {
            Event::Key(key) => {
                if key.kind != KeyEventKind::Press {
                    continue;
                }

                if app.file_map_open() {
                    // File map mode
                    match key.code {
                        KeyCode::Esc | KeyCode::Tab => app.toggle_file_map(),
                        KeyCode::Up | KeyCode::Char('k') => app.file_map_up(),
                        KeyCode::Down | KeyCode::Char('j') => app.file_map_down(),
                        KeyCode::Enter => app.file_map_select(),
                        KeyCode::Char('v') => {
                            let idx = app.file_map_selected();
                            app.toggle_viewed(idx);
                        }
                        KeyCode::Char('q') => break,
                        _ => {}
                    }
                } else {
                    // Normal mode
                    match key.code {
                        KeyCode::Char('q') => break,
                        KeyCode::Char('j') | KeyCode::Down => app.scroll_down(1),
                        KeyCode::Char('k') | KeyCode::Up => app.scroll_up(1),
                        KeyCode::Char('n') => app.next_file(),
                        KeyCode::Char('N') => app.prev_file(),
                        KeyCode::Char('v') => {
                            let idx = app.current_file();
                            app.toggle_viewed(idx);
                        }
                        KeyCode::Tab => app.toggle_file_map(),
                        KeyCode::PageDown => app.scroll_down(20),
                        KeyCode::PageUp => app.scroll_up(20),
                        _ => {}
                    }
                }
            }
            Event::Mouse(mouse) => {
                match mouse.kind {
                    MouseEventKind::ScrollUp => app.scroll_up(3),
                    MouseEventKind::ScrollDown => app.scroll_down(3),
                    MouseEventKind::Down(crossterm::event::MouseButton::Left) => {
                        // row relative to diff area (subtract 1 for top status bar)
                        if mouse.row > 0 && mouse.row < terminal.size()?.height - 1 {
                            let diff_row = (mouse.row - 1) as usize;
                            match app.element_at_row(diff_row) {
                                app::ClickTarget::FileHeader(idx) => {
                                    if app.is_viewed(idx) {
                                        app.toggle_viewed(idx); // expand
                                    } else {
                                        app.jump_to_file(idx);
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    restore_terminal()?;
    Ok(())
}

fn restore_terminal() -> Result<(), Box<dyn std::error::Error>> {
    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen, DisableMouseCapture)?;
    Ok(())
}
