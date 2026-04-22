use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoveEntry {
    pub source: PathBuf,
    pub target: PathBuf,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct History {
    pub entries: Vec<MoveEntry>,
}

impl History {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let path = Self::history_path()?;
        if path.exists() {
            let content = fs::read_to_string(&path)?;
            let history: History = serde_json::from_str(&content)?;
            Ok(history)
        } else {
            Ok(History::default())
        }
    }

    pub fn history_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("~/.config"))
            .join("fileguard");
        Ok(config_dir.join("history.json"))
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let path = Self::history_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(self)?;
        fs::write(&path, content)?;
        Ok(())
    }

    pub fn add(&mut self, source: PathBuf, target: PathBuf) {
        self.entries.push(MoveEntry {
            source,
            target,
            timestamp: chrono::Utc::now().to_rfc3339(),
        });
    }

    pub fn last(&self) -> Option<&MoveEntry> {
        self.entries.last()
    }

    pub fn pop(&mut self) -> Option<MoveEntry> {
        self.entries.pop()
    }
}

pub fn undo_last() -> Result<(), Box<dyn std::error::Error>> {
    let mut history = History::load()?;
    if let Some(entry) = history.pop() {
        if Path::new(&entry.target).exists() {
            fs::rename(&entry.target, &entry.source)?;
            println!("Restored: {} -> {}", entry.target.display(), entry.source.display());
        }
        history.save()?;
    } else {
        println!("No history to undo.");
    }
    Ok(())
}