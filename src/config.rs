use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    #[serde(default)]
    pub watch_dirs: Vec<PathBuf>,
    #[serde(default = "default_archive_root")]
    pub archive_root: PathBuf,
    #[serde(default)]
    pub auto_run: AutoRunConfig,
    #[serde(default)]
    pub categories: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub rules: RulesConfig,
    #[serde(default = "default_recent_count")]
    pub recent_count: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AutoRunConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_interval")]
    pub interval_minutes: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RulesConfig {
    #[serde(default)]
    pub skip_patterns: Vec<String>,
}

fn default_archive_root() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("~"))
        .join("Downloads-Archive")
}

fn default_interval() -> u64 {
    60
}

fn default_recent_count() -> usize {
    50
}

impl Default for AutoRunConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            interval_minutes: default_interval(),
        }
    }
}

impl Default for RulesConfig {
    fn default() -> Self {
        Self {
            skip_patterns: vec![
                r"^\..*".to_string(),
                r".*\.part$".to_string(),
                r".*\.crdownload$".to_string(),
                r".*\.download$".to_string(),
                r".*\.tmp$".to_string(),
            ],
        }
    }
}

impl Config {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let config_path = Self::config_path()?;
        if config_path.exists() {
            let content = fs::read_to_string(&config_path)?;
            let config: Config = serde_yaml::from_str(&content)?;
            Ok(config)
        } else {
            let config = Self::default();
            config.save()?;
            Ok(config)
        }
    }

    pub fn config_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("~/.config"))
            .join("fileguard");
        Ok(config_dir.join("config.yaml"))
    }

    pub fn default() -> Self {
        Self {
            watch_dirs: vec![
                dirs::home_dir().unwrap_or_else(|| PathBuf::from("~")).join("Downloads"),
                dirs::home_dir().unwrap_or_else(|| PathBuf::from("~")).join("Documents"),
            ],
            archive_root: default_archive_root(),
            auto_run: AutoRunConfig::default(),
            categories: default_categories(),
            rules: RulesConfig::default(),
            recent_count: default_recent_count(),
        }
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let config_path = Self::config_path()?;
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = serde_yaml::to_string(self)?;
        fs::write(&config_path, content)?;
        Ok(())
    }
}

fn default_categories() -> HashMap<String, Vec<String>> {
    let mut categories = HashMap::new();
    categories.insert(
        "Projects".to_string(),
        vec![
            ".py", ".js", ".html", ".css", ".cpp", ".c", ".java", ".go", ".php", ".rb", ".sh",
            ".json", ".xml", ".yaml", ".yml", ".toml", ".sql", ".rs", ".ts", ".jsx", ".vue",
            ".scss", ".sass", ".step", ".stp", ".iges", ".igs", ".stl", ".3mf", ".obj", ".fbx",
            ".blend", ".max", ".c4d", ".gcode", ".md",
        ]
        .into_iter()
        .map(|s| s.to_string())
        .collect(),
    );
    categories.insert(
        "Media".to_string(),
        vec![
            ".jpg", ".jpeg", ".png", ".gif", ".bmp", ".svg", ".webp", ".tiff", ".ico",
            ".raw", ".psd", ".ai", ".xcf", ".mp4", ".avi", ".mkv", ".mov", ".wmv",
            ".flv", ".webm", ".m4v", ".mpeg", ".mpg", ".3gp", ".mp3", ".wav", ".ogg",
            ".flac", ".aac", ".m4a", ".wma", ".opus",
        ]
        .into_iter()
        .map(|s| s.to_string())
        .collect(),
    );
    categories.insert(
        "Documents".to_string(),
        vec![
            ".pdf", ".doc", ".docx", ".txt", ".rtf", ".odt", ".ods", ".odp", ".ppt",
            ".pptx", ".xls", ".xlsx", ".csv", ".tex", ".epub", ".ics", ".vcf",
        ]
        .into_iter()
        .map(|s| s.to_string())
        .collect(),
    );
    categories.insert(
        "Archives".to_string(),
        vec![
            ".zip", ".rar", ".7z", ".tar", ".gz", ".bz2", ".xz", ".tgz", ".iso",
        ]
        .into_iter()
        .map(|s| s.to_string())
        .collect(),
    );
    categories.insert(
        "Software".to_string(),
        vec![
            ".deb", ".rpm", ".exe", ".msi", ".pkg", ".dmg", ".apk", ".appimage",
        ]
        .into_iter()
        .map(|s| s.to_string())
        .collect(),
    );
    categories.insert(
        "Images".to_string(),
        vec![
            ".jpg", ".jpeg", ".png", ".gif", ".bmp", ".svg", ".webp", ".tiff", ".ico",
            ".raw", ".psd", ".ai", ".xcf",
        ]
        .into_iter()
        .map(|s| s.to_string())
        .collect(),
    );
    categories.insert(
        "Videos".to_string(),
        vec![
            ".mp4", ".avi", ".mkv", ".mov", ".wmv", ".flv", ".webm", ".m4v", ".mpeg", ".mpg", ".3gp",
        ]
        .into_iter()
        .map(|s| s.to_string())
        .collect(),
    );
    categories.insert(
        "Audio".to_string(),
        vec![
            ".mp3", ".wav", ".ogg", ".flac", ".aac", ".m4a", ".wma", ".opus",
        ]
        .into_iter()
        .map(|s| s.to_string())
        .collect(),
    );
    categories
}