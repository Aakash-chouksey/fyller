use regex::Regex;
use std::collections::HashMap;
use std::path::Path;

pub fn get_category(extension: &str, categories: &HashMap<String, Vec<String>>) -> String {
    let ext = extension.to_lowercase();
    for (category, extensions) in categories {
        if extensions.contains(&ext) {
            return category.clone();
        }
    }
    "Temporary".to_string()
}

pub fn should_skip(filename: &str, patterns: &[String]) -> bool {
    for pattern in patterns {
        if let Ok(regex) = Regex::new(pattern) {
            if regex.is_match(filename) {
                return true;
            }
        }
    }
    false
}

pub fn get_extension(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|s| format!(".{}", s.to_lowercase()))
        .unwrap_or_default()
}