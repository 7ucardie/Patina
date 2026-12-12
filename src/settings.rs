//! What Patina remembers between runs: `key = value` lines in one small file.

use std::collections::BTreeMap;
use std::path::PathBuf;

/// Where Patina keeps its settings, the user's themes and the apps they added.
pub fn dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("Library/Application Support/Patina"))
}

pub struct Settings {
    file: Option<PathBuf>,
    values: BTreeMap<String, String>,
}

pub fn parse(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim().to_string(), value.trim().to_string()))
        .filter(|(key, _)| !key.is_empty() && !key.starts_with('#'))
        .collect()
}

/// The settings as the file holds them now, for a process that only reads them: `patina mcp`
/// checks AI mode again for every message, so a change in the window counts at once.
pub fn read() -> BTreeMap<String, String> {
    dir()
        .and_then(|dir| std::fs::read_to_string(dir.join("settings")).ok())
        .map(|text| parse(&text))
        .unwrap_or_default()
}

impl Settings {
    pub fn load() -> Settings {
        let file = dir().map(|dir| dir.join("settings"));
        Settings {
            file,
            values: read(),
        }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }

    /// Remembers the value and writes the file. A failure to write is not worth a dialog: the
    /// choice simply does not survive the restart.
    pub fn set(&mut self, key: &str, value: &str) {
        if self.get(key) == Some(value) {
            return;
        }
        self.values.insert(key.to_string(), value.to_string());
        let Some(file) = &self.file else { return };
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let text: String = self
            .values
            .iter()
            .map(|(key, value)| format!("{key} = {value}\n"))
            .collect();
        let _ = std::fs::write(file, text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_key_value_lines() {
        let values = parse("theme = Mint\n# note = x\nrail=redline, github:a/b\n\nbroken line\n");
        assert_eq!(values.get("theme").map(String::as_str), Some("Mint"));
        assert_eq!(
            values.get("rail").map(String::as_str),
            Some("redline, github:a/b")
        );
        assert_eq!(values.len(), 2);
    }
}
