use crate::categories::{get_category, get_extension, should_skip};
use crate::config::Config;
use crate::history::History;
use chrono::Local;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub struct Organizer {
    config: Config,
    history: History,
}

impl Organizer {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let config = Config::load()?;
        let history = History::load()?;
        Ok(Self { config, history })
    }

    pub fn run(&mut self, dry_run: bool) -> Result<(u32, u32), Box<dyn std::error::Error>> {
        let mut moved = 0;
        let mut skipped = 0;

        let watch_dirs: Vec<PathBuf> = self.config.watch_dirs.clone();
        let skip_patterns = self.config.rules.skip_patterns.clone();

        for watch_dir in watch_dirs {
            if !watch_dir.exists() {
                println!("Watch dir not found: {}", watch_dir.display());
                continue;
            }

            let entries: Vec<_> = WalkDir::new(&watch_dir)
                .max_depth(1)
                .into_iter()
                .filter_map(|e| e.ok())
                .collect();

            for entry in entries {
                let path = entry.path().to_path_buf();
                if path.is_dir() {
                    continue;
                }

                let filename = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if should_skip(filename, &skip_patterns) {
                    skipped += 1;
                    continue;
                }

                match self.process_file(&path, dry_run) {
                    Ok(true) => moved += 1,
                    Ok(false) => skipped += 1,
                    Err(e) => {
                        println!("Error: {}", e);
                        skipped += 1;
                    }
                }
            }
        }

        if !dry_run {
            self.history.save()?;
            self.update_recent()?;
        }

        Ok((moved, skipped))
    }

    fn process_file(&mut self, source: &Path, dry_run: bool) -> Result<bool, Box<dyn std::error::Error>> {
        let filename = source.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let ext = get_extension(source);
        let category = get_category(&ext, &self.config.categories);

        let stat = fs::metadata(source)?;
        let modified = stat.modified()?;
        let datetime: chrono::DateTime<Local> = modified.into();
        let year = datetime.format("%Y").to_string();
        let month = datetime.format("%m_%B").to_string();

        let target_dir = self.config.archive_root.join(&year).join(&month).join(&category);
        let target = target_dir.join(filename);

        if dry_run {
            println!("  Would move: {} -> {}", filename, target.display());
            return Ok(true);
        }

        fs::create_dir_all(&target_dir)?;
        
        let final_target = self.resolve_conflict(&target);
        fs::rename(source, &final_target)?;

        self.history.add(source.to_path_buf(), final_target.clone());
        
        println!("Moved: {} -> {}", filename, final_target.display());
        Ok(true)
    }

    fn resolve_conflict(&self, path: &Path) -> PathBuf {
        if !path.exists() {
            return path.to_path_buf();
        }

        let _filename = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
        let parent = path.parent().unwrap_or(Path::new("."));
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
        let ext = path.extension().and_then(|e| e.to_str());

        let mut counter = 1;
        loop {
            let new_name = match ext {
                Some(e) => format!("{}_{}.{}", stem, counter, e),
                None => format!("{}_{}", stem, counter),
            };
            let new_path = parent.join(new_name);
            if !new_path.exists() {
                return new_path;
            }
            counter += 1;
        }
    }

    fn update_recent(&self) -> Result<(), Box<dyn std::error::Error>> {
        let recent_dir = self.config.archive_root.join("_Recent");
        fs::create_dir_all(&recent_dir)?;

        let mut files: Vec<_> = WalkDir::new(&self.config.archive_root)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_file())
            .collect();

        files.sort_by(|a, b| {
            let ta = a.path().metadata().and_then(|m| m.modified()).ok();
            let tb = b.path().metadata().and_then(|m| m.modified()).ok();
            tb.cmp(&ta)
        });

        for entry in files.iter().take(self.config.recent_count) {
            let path = entry.path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let link = recent_dir.join(name);

            if link.exists() {
                fs::remove_file(&link)?;
            }
            
            #[cfg(unix)]
            {
                use std::os::unix::fs::symlink;
                symlink(path, &link).ok();
            }
        }

        Ok(())
    }

    pub fn search(&self, query: &str) -> Result<(), Box<dyn std::error::Error>> {
        let query_lower = query.to_lowercase();
        let mut results: Vec<_> = Vec::new();

        for entry in WalkDir::new(&self.config.archive_root)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_file())
        {
            let name = entry.path().file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name.to_lowercase().contains(&query_lower) {
                results.push(entry.path().to_path_buf());
            }
        }

        if results.is_empty() {
            println!("No files found matching '{}'", query);
        } else {
            println!("Found {} results:", results.len());
            for path in results.iter().take(20) {
                let rel = path.strip_prefix(&self.config.archive_root).unwrap_or(path);
                println!("  {}", rel.display());
            }
        }

        Ok(())
    }

    pub fn recent(&self) -> Result<(), Box<dyn std::error::Error>> {
        let recent_dir = self.config.archive_root.join("_Recent");

        if !recent_dir.exists() {
            println!("No recent files yet.");
            return Ok(());
        }

        let mut files: Vec<_> = fs::read_dir(&recent_dir)?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_symlink())
            .collect();

        files.sort_by(|a, b| {
            let ta = a.path().metadata().and_then(|m| m.modified()).ok();
            let tb = b.path().metadata().and_then(|m| m.modified()).ok();
            tb.cmp(&ta)
        });

        println!("Recent files:");
        for entry in files.iter().take(20) {
            let name = entry.file_name();
            println!("  {}", name.to_str().unwrap_or(""));
        }

        Ok(())
    }
}