# FileGuard

**Intelligent file organization CLI for Linux**

Automatically organizes files from Downloads and Documents into a structured archive. Safe, offline-first, with full undo capability.

## Features

- **Automatic Organization** - Categorizes files by type into `~/Downloads-Archive/YYYY/MM/Category/`
- **Full Undo** - Never lose a file, history tracking with one-command restore
- **Dry-Run Mode** - Preview changes before applying
- **Watch Mode** - Continuous organization on schedule
- **Search** - Find files by name in your archive
- **Recent Files** - Quick access to latest files via symlinks
- **Configurable** - Custom rules, categories, and directories

## Installation

```bash
cargo install fileguard
# OR
cargo build --release
sudo cp target/release/fileguard /usr/local/bin/
```

## Usage

```bash
# Preview organization (dry-run)
fileguard run --dry-run

# Run organization
fileguard run

# Watch for changes (every 60 seconds)
fileguard watch

# Undo last operation
fileguard undo

# Search archive
fileguard search "invoice"

# Recent files
fileguard recent
```

## Configuration

Edit `~/.config/fileguard/config.yaml`:

```yaml
watch_dirs:
  - ~/Downloads
  - ~/Documents

archive_root: ~/Downloads-Archive

categories:
  Projects: [".py", ".js", ".md", ...]
  Documents: [".pdf", ".docx", ".txt", ...]
  Media: [".jpg", ".mp4", ".mp3", ...]
  Archives: [".zip", ".rar", ".7z", ...]

rules:
  skip_patterns:
    - '^\..*'           # Hidden files
    - '.*\.part$'       # Incomplete downloads
    - '.*\.crdownload$'

recent_count: 50
```

## Archive Structure

```
~/Downloads-Archive/
├── 2026/
│   ├── 04_April/
│   │   ├── Projects/
│   │   ├── Documents/
│   │   ├── Media/
│   │   └── Archives/
│   └── 05_May/
└── _Recent/          # Symlinks to latest files
```

## Safety

- **Never deletes** - All files moved to archive, never deleted
- **Dry-run default** - Preview with `--dry-run` before any changes
- **Full undo** - Restore any move with `fileguard undo`
- **Conflict handling** - Automatic numeric suffix for duplicates

## License

MIT