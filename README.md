# mikurabe

Terminal-based git diff viewer for file-by-file code review, inspired by GitHub's "Files changed" tab.

## Features

- File-by-file diff review with "viewed" status tracking
- Syntax highlighting
- File map overlay for quick navigation and progress tracking
- Mouse support (scroll and click file headers)
- Optimized for narrow, tall terminal panes

## Installation

```sh
git clone https://github.com/eccyun/mikurabe.git
cd mikurabe
cargo install --path .
```

Requires Rust 1.85 or later.

## Usage

Navigate to any git repository with changes on a feature branch, then run:

```sh
mikurabe
```

mikurabe shows the diff between your current branch and the base branch (main or master).

## Keybindings

### Normal Mode

| Key | Action |
|-----|--------|
| `j` / `↓` | Scroll down |
| `k` / `↑` | Scroll up |
| `n` | Next file |
| `N` | Previous file |
| `v` | Toggle file as viewed |
| `Tab` | Open file map |
| `PageDown` | Page down |
| `PageUp` | Page up |
| `q` | Quit |

Mouse scroll and click on file headers are also supported.

### File Map Mode

| Key | Action |
|-----|--------|
| `j` / `↓` | Move down |
| `k` / `↑` | Move up |
| `Enter` | Jump to file |
| `v` | Toggle viewed |
| `Esc` / `Tab` | Close |
| `q` | Quit |

## License

[MIT](LICENSE)
