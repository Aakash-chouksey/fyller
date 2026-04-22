# File Organization System Design

**Date:** 2026-04-22
**Status:** Approved

## 1. Overview

A Linux CLI tool that automatically organizes files from Downloads and Documents folders into a structured archive, with optional interactive AI mode for assisted decisions.

**Core principles:**
- Keep source folders clean
- Full undo capability
- Offline-first - AI only when explicitly invoked
- Safety: never delete, always archive

## 2. Architecture

### 2.1 Two Modes

1. **Automatic Mode (Core CLI)**
   - Rule-based organization
   - Runs on schedule or manually
   - No AI involvement

2. **Interactive Mode**
   - AI-assisted sessions
   - User reviews suggestions before changes
   - Explicitly invoked with `fileguard ai`

### 2.2 Components

```
fileguard/
├── cli/              # Command-line interface
├── core/             # Rule engine, file operations
├── config/           # Configuration management
├── archive/          # Archive organization logic
├── history/          # Undo/redo tracking
└── ai/               # Optional AI integration (offline by default)
```

## 3. Core CLI Commands

| Command | Description |
|---------|-------------|
| `fileguard run` | Run organization once |
| `fileguard watch` | Continuous watch mode |
| `fileguard undo` | Undo last operation |
| `fileguard search <query>` | Search archive |
| `fileguard recent` | Show recent files |
| `fileguard ai` | Interactive AI session |

## 4. Organization Rules

### 4.1 Categories

- **Projects:** `.py`, `.js`, `.html`, `.css`, `.cpp`, `.c`, `.java`, `.go`, `.php`, `.rb`, `.sh`, `.json`, `.xml`, `.yaml`, `.yml`, `.toml`, `.sql`, `.rs`, `.ts`, `.jsx`, `.vue`, `.scss`, `.sass`, `.step`, `.stp`, `.iges`, `.igs`, `.stl`, `.3mf`, `.obj`, `.fbx`, `.blend`, `.max`, `.c4d`, `.gcode`, `.md`
- **Media:** `.jpg`, `.jpeg`, `.png`, `.gif`, `.bmp`, `.svg`, `.webp`, `.tiff`, `.ico`, `.raw`, `.psd`, `.ai`, `.xcf`, `.mp4`, `.avi`, `.mkv`, `.mov`, `.wmv`, `.flv`, `.webm`, `.m4v`, `.mpeg`, `.mpg`, `.3gp`, `.mp3`, `.wav`, `.ogg`, `.flac`, `.aac`, `.m4a`, `.wma`, `.opus`
- **Documents:** `.pdf`, `.doc`, `.docx`, `.txt`, `.rtf`, `.odt`, `.ods`, `.odp`, `.ppt`, `.pptx`, `.xls`, `.xlsx`, `.csv`, `.tex`, `.epub`, `.ics`, `.vcf`
- **Archives:** `.zip`, `.rar`, `.7z`, `.tar`, `.gz`, `.bz2`, `.xz`, `.tgz`, `.iso`
- **Software:** `.deb`, `.rpm`, `.exe`, `.msi`, `.pkg`, `.dmg`, `.apk`, `.appimage`

### 4.2 Target Structure

```
~/Downloads-Archive/
├── 2026/
│   ├── 04_April/
│   │   ├── Projects/
│   │   ├── Media/
│   │   ├── Documents/
│   │   └── Archives/
│   └── 05_May/
│       └── ...
└── _Recent/          # Symlinks to latest files
```

### 4.3 Skip Patterns

- Hidden files (`.`)
- Incomplete downloads (`.part`, `.crdownload`, `.download`)
- Temporary files (`.tmp`, `.~`)

## 5. Safety Features

- **Dry-run by default:** All operations previewed first
- **Undo history:** Full move history in `~/.config/fileguard/history.json`
- **Never delete:** Only move/archive operations
- **Conflict resolution:** Append numeric suffix for duplicates

## 6. Configuration

`~/.config/fileguard/config.yaml`:

```yaml
watch_dirs:
  - ~/Downloads
  - ~/Documents
archive_root: ~/Downloads-Archive
auto_run:
  enabled: true
  interval_minutes: 60
categories:
  # Custom extensions per category
rules:
  skip_patterns:
    - '^\..*'
    - '.*\.part$'
    - '.*\.crdownload$'
recent_count: 50
```

## 7. Interactive AI Mode

**Trigger:** `fileguard ai`

**Flow:**
1. Scan watch_dirs for files needing decisions
2. Present suggestions (rename, categorize, etc.)
3. User accepts/modifies/rejects each
4. Apply changes after confirmation
5. Full undo available after

**AI Behavior:**
- Runs locally if possible (ollama, etc.)
- Falls back to cloud API if configured
- Disabled by default

## 8. Data Flow

```
Source (Downloads/Documents)
    ↓
Rule Engine (categorize by extension)
    ↓
Timestamp Analysis (file creation/modification time)
    ↓
Target Path (Archive/YYYY/MM/Category/)
    ↓
Move file + create symlink in _Recent/
    ↓
Record in history for undo
```

## 9. Implementation Language

**Recommended: Rust**
- Performance
- Cross-platform
- Clean CLI libraries (clap)
- Easy distribution

Alternative: Go (similar benefits)

## 10. Future Considerations

- Plugin system for custom rules
- WebUI for search and management
- Integration with desktop file managers
- Cloud sync for archive metadata
