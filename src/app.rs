use std::collections::HashSet;
use crate::types::*;

#[derive(Debug, PartialEq)]
pub enum ClickTarget {
    FileHeader(usize),
    DiffContent(usize),
    None,
}

pub struct App {
    files: Vec<FileDiff>,
    scroll_offset: usize,
    viewed: HashSet<usize>,
    file_map_open: bool,
    file_map_selected: usize,
    branch_name: String,
    base_branch: String,
}

impl App {
    pub fn new(files: Vec<FileDiff>, branch_name: String, base_branch: String) -> Self {
        Self {
            files,
            scroll_offset: 0,
            viewed: HashSet::new(),
            file_map_open: false,
            file_map_selected: 0,
            branch_name,
            base_branch,
        }
    }

    pub fn files(&self) -> &[FileDiff] { &self.files }
    pub fn scroll_offset(&self) -> usize { self.scroll_offset }
    pub fn current_file(&self) -> usize {
        let mut accumulated = 0;
        for (idx, _) in self.files.iter().enumerate() {
            let lines = self.rendered_lines_for_file(idx);
            if accumulated + lines > self.scroll_offset {
                return idx;
            }
            accumulated += lines;
        }
        self.files.len().saturating_sub(1)
    }
    pub fn viewed_count(&self) -> usize { self.viewed.len() }
    pub fn file_count(&self) -> usize { self.files.len() }
    pub fn is_viewed(&self, idx: usize) -> bool { self.viewed.contains(&idx) }
    pub fn file_map_open(&self) -> bool { self.file_map_open }
    pub fn file_map_selected(&self) -> usize { self.file_map_selected }
    pub fn branch_name(&self) -> &str { &self.branch_name }
    pub fn base_branch(&self) -> &str { &self.base_branch }

    pub fn rendered_lines_for_file(&self, idx: usize) -> usize {
        if self.viewed.contains(&idx) {
            return 1;
        }
        let file = &self.files[idx];
        let hunk_lines: usize = file.hunks.iter().map(|h| 1 + h.lines.len()).sum();
        1 + hunk_lines
    }

    pub fn total_rendered_lines(&self) -> usize {
        (0..self.files.len()).map(|i| self.rendered_lines_for_file(i)).sum()
    }

    pub fn file_start_line(&self, file_idx: usize) -> usize {
        (0..file_idx).map(|i| self.rendered_lines_for_file(i)).sum()
    }

    pub fn scroll_down(&mut self, amount: usize) {
        self.scroll_offset = self.scroll_offset.saturating_add(amount);
        let max = self.total_rendered_lines().saturating_sub(1);
        if self.scroll_offset > max {
            self.scroll_offset = max;
        }
    }

    pub fn scroll_up(&mut self, amount: usize) {
        self.scroll_offset = self.scroll_offset.saturating_sub(amount);
    }

    pub fn toggle_viewed(&mut self, idx: usize) {
        if idx >= self.files.len() { return; }
        let file_start = self.file_start_line(idx);

        if self.viewed.contains(&idx) {
            self.viewed.remove(&idx);
            let expanded_lines = self.rendered_lines_for_file(idx);
            let added = expanded_lines - 1;
            if file_start < self.scroll_offset {
                self.scroll_offset += added;
            }
        } else {
            let current_lines = self.rendered_lines_for_file(idx);
            let removed = current_lines - 1;
            self.viewed.insert(idx);
            if file_start < self.scroll_offset {
                self.scroll_offset = self.scroll_offset.saturating_sub(removed);
            }
        }
    }

    pub fn jump_to_file(&mut self, idx: usize) {
        if idx < self.files.len() {
            self.scroll_offset = self.file_start_line(idx);
        }
    }

    pub fn next_file(&mut self) {
        let current = self.current_file();
        if current + 1 < self.files.len() { self.jump_to_file(current + 1); }
    }

    pub fn prev_file(&mut self) {
        let current = self.current_file();
        if current > 0 { self.jump_to_file(current - 1); }
    }

    pub fn toggle_file_map(&mut self) {
        self.file_map_open = !self.file_map_open;
        if self.file_map_open {
            self.file_map_selected = self.current_file();
        }
    }

    pub fn file_map_down(&mut self) {
        if self.file_map_selected + 1 < self.files.len() { self.file_map_selected += 1; }
    }

    pub fn file_map_up(&mut self) {
        self.file_map_selected = self.file_map_selected.saturating_sub(1);
    }

    pub fn file_map_select(&mut self) {
        let idx = self.file_map_selected;
        self.file_map_open = false;
        self.jump_to_file(idx);
    }

    /// Given a click row (relative to diff area top), return what was clicked.
    pub fn element_at_row(&self, row: usize) -> ClickTarget {
        let absolute_row = self.scroll_offset + row;
        let mut accumulated = 0;

        for (idx, _file) in self.files.iter().enumerate() {
            let lines = self.rendered_lines_for_file(idx);
            if absolute_row < accumulated + lines {
                if absolute_row == accumulated {
                    // Clicked on file header (or collapsed row)
                    return ClickTarget::FileHeader(idx);
                }
                return ClickTarget::DiffContent(idx);
            }
            accumulated += lines;
        }

        ClickTarget::None
    }
}
