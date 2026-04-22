# File Organization System - Implementation Plan

**Date:** 2026-04-22
**Status:** Draft
**Based on:** `docs/superpowers/specs/2026-04-22-file-organization-design.md`

## Phase 1: Core CLI (MVP)

### 1.1 Project Setup
- [ ] Initialize Rust project with `cargo init --bin fileguard`
- [ ] Add dependencies: clap (CLI), serde/yaml (config), chrono (dates), walkdir (file ops)
- [ ] Create directory structure per spec section 2.2

### 1.2 Configuration Module
- [ ] Define config struct with serde
- [ ] Load config from `~/.config/fileguard/config.yaml`
- [ ] Create default config file if missing
- [ ] Validate paths (expand `~`, resolve relative)

### 1.3 File Operations Core
- [ ] Get file timestamp (mtime on Linux, fallback)
- [ ] Categorize by extension (match against rules)
- [ ] Check skip patterns (regex match)
- [ ] Generate target path: `ArchiveRoot/YYYY/MM/Category/`
- [ ] Handle filename conflicts (append `_1`, `_2`, etc.)
- [ ] Move file with shutil equivalent
- [ ] Create symlink in `_Recent/`

### 1.4 History/Undo
- [ ] History struct: source, target, timestamp
- [ ] Load/save to JSON
- [ ] Undo last move

### 1.5 CLI Commands
- [ ] `fileguard run` - single organization pass
- [ ] `fileguard watch` - continuous (configurable interval)
- [ ] `fileguard undo` - reverse last move
- [ ] `fileguard search <query>` - search archive by filename
- [ ] `fileguard recent` - list symlinks in `_Recent/`

### 1.6 Dry-run Mode
- [ ] Add `--dry-run` / `-n` flag to all commands
- [ ] Print planned actions without executing

---

## Phase 2: Interactive AI Mode

### 2.1 AI Integration
- [ ] Detect local Ollama availability
- [ ] Send file list for suggestions
- [ ] Parse AI response (structured JSON)
- [ ] Present suggestions to user
- [ ] Accept/modify/reject flow

### 2.2 Commands
- [ ] `fileguard ai` - interactive session

---

## Phase 3: Polish

### 3.1 Output
- [ ] Colored CLI output
- [ ] Progress indicators
- [ ] Summary after each run

### 3.2 Testing
- [ ] Unit tests for categorization
- [ ] Integration tests with temp dirs
- [ ] Undo/redo tests

### 3.3 Distribution
- [ ] `cargo build --release`
- [ ] Binary installation to PATH

---

## Task Order

1. Project setup + config
2. File categorization + move
3. History + undo
4. CLI commands
5. Watch mode
6. Search + recent
7. AI mode (optional)
8. Testing + polish

---

## File Structure

```
fileguard/
├── Cargo.toml
├── src/
│   ├── main.rs           # CLI entry
│   ├── config.rs         # Config loading
│   ├── organizer.rs       # Core logic
│   ├── categories.rs     # Extension rules
│   ├── history.rs        # Undo tracking
│   ├── cli.rs           # Clap commands
│   └── ai.rs           # AI integration
└── config.yaml.example
```