use crate::types::*;

/// Parse a unified diff string into a list of FileDiff structs.
pub fn parse_diff(input: &str) -> Vec<FileDiff> {
    let mut files: Vec<FileDiff> = Vec::new();
    let lines: Vec<&str> = input.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        if !lines[i].starts_with("diff --git ") {
            i += 1;
            continue;
        }

        let mut old_path: Option<String> = None;
        let mut new_path = String::new();
        let mut kind = FileChangeKind::Modified;
        let mut hunks: Vec<Hunk> = Vec::new();
        let mut additions = 0usize;
        let mut deletions = 0usize;

        // Parse the "diff --git a/path b/path" line for default paths
        let diff_header = lines[i];
        if let Some((a, b)) = parse_diff_header(diff_header) {
            old_path = Some(a);
            new_path = b;
        }

        i += 1;

        // Parse metadata lines until we hit a hunk or next diff
        while i < lines.len() && !lines[i].starts_with("diff --git ") {
            let line = lines[i];

            if line.starts_with("new file mode") {
                kind = FileChangeKind::Added;
                old_path = None;
            } else if line.starts_with("deleted file mode") {
                kind = FileChangeKind::Deleted;
            } else if line.starts_with("rename from ") {
                kind = FileChangeKind::Renamed;
                old_path = Some(line.strip_prefix("rename from ").unwrap().to_string());
            } else if line.starts_with("rename to ") {
                new_path = line.strip_prefix("rename to ").unwrap().to_string();
            } else if line.starts_with("Binary files") {
                kind = FileChangeKind::Binary;
            } else if line.starts_with("--- ") {
                if line != "--- /dev/null" {
                    if let Some(path) = line.strip_prefix("--- a/") {
                        old_path = Some(path.to_string());
                    }
                }
            } else if line.starts_with("+++ ") {
                if line != "+++ /dev/null" {
                    if let Some(path) = line.strip_prefix("+++ b/") {
                        new_path = path.to_string();
                    }
                }
            } else if line.starts_with("@@ ") {
                let hunk = parse_hunk(&lines, &mut i);
                additions += hunk.lines.iter().filter(|l| l.kind == DiffLineKind::Add).count();
                deletions += hunk.lines.iter().filter(|l| l.kind == DiffLineKind::Remove).count();
                hunks.push(hunk);
                continue; // parse_hunk advances i
            }

            i += 1;
        }

        files.push(FileDiff {
            old_path,
            new_path,
            kind,
            hunks,
            additions,
            deletions,
        });
    }

    files
}

fn parse_diff_header(line: &str) -> Option<(String, String)> {
    let rest = line.strip_prefix("diff --git ")?;
    let rest = rest.strip_prefix("a/")?;
    let sep = " b/";
    let pos = rest.rfind(sep)?;
    let a = rest[..pos].to_string();
    let b = rest[pos + sep.len()..].to_string();
    Some((a, b))
}

fn parse_hunk(lines: &[&str], i: &mut usize) -> Hunk {
    let header_line = lines[*i];
    let (old_start, old_count, new_start, new_count) = parse_hunk_header(header_line);
    let header = header_line.to_string();

    *i += 1;

    let mut hunk_lines: Vec<DiffLine> = Vec::new();
    let mut old_line = old_start;
    let mut new_line = new_start;

    while *i < lines.len() {
        let line = lines[*i];

        if line.starts_with("diff --git ") || line.starts_with("@@ ") {
            break;
        }

        if let Some(content) = line.strip_prefix('+') {
            hunk_lines.push(DiffLine {
                kind: DiffLineKind::Add,
                content: content.to_string(),
                old_lineno: None,
                new_lineno: Some(new_line),
            });
            new_line += 1;
        } else if let Some(content) = line.strip_prefix('-') {
            hunk_lines.push(DiffLine {
                kind: DiffLineKind::Remove,
                content: content.to_string(),
                old_lineno: Some(old_line),
                new_lineno: None,
            });
            old_line += 1;
        } else if let Some(content) = line.strip_prefix(' ') {
            hunk_lines.push(DiffLine {
                kind: DiffLineKind::Context,
                content: content.to_string(),
                old_lineno: Some(old_line),
                new_lineno: Some(new_line),
            });
            old_line += 1;
            new_line += 1;
        } else if line == "\\ No newline at end of file" {
            // Skip this marker
        } else {
            hunk_lines.push(DiffLine {
                kind: DiffLineKind::Context,
                content: line.to_string(),
                old_lineno: Some(old_line),
                new_lineno: Some(new_line),
            });
            old_line += 1;
            new_line += 1;
        }

        *i += 1;
    }

    Hunk {
        old_start,
        old_count,
        new_start,
        new_count,
        header,
        lines: hunk_lines,
    }
}

fn parse_hunk_header(line: &str) -> (usize, usize, usize, usize) {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let old = parts.get(1).unwrap_or(&"-0,0");
    let new = parts.get(2).unwrap_or(&"+0,0");

    let (old_start, old_count) = parse_range(old.strip_prefix('-').unwrap_or(old));
    let (new_start, new_count) = parse_range(new.strip_prefix('+').unwrap_or(new));

    (old_start, old_count, new_start, new_count)
}

fn parse_range(s: &str) -> (usize, usize) {
    if let Some((start, count)) = s.split_once(',') {
        (
            start.parse().unwrap_or(0),
            count.parse().unwrap_or(0),
        )
    } else {
        (s.parse().unwrap_or(0), 1)
    }
}
