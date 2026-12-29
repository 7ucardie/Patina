//! What Patina remembers between runs: `key = value` lines in one small file.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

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
        if self.try_set(key, value).is_err() {
            self.values.insert(key.to_string(), value.to_string());
        }
    }

    /// Changes the value only if the file takes it: for what `patina mcp` reads from that file, where
    /// a window that says off while the file says on would be a lie.
    pub fn try_set(&mut self, key: &str, value: &str) -> Result<(), String> {
        if self.get(key) == Some(value) {
            return Ok(());
        }
        let mut values = self.values.clone();
        values.insert(key.to_string(), value.to_string());
        if let Some(file) = &self.file {
            write(file, &values).map_err(|e| format!("{}: {e}", file.display()))?;
        }
        self.values = values;
        Ok(())
    }
}

/// Written next to it and renamed over it, so a reader never sees half a file.
fn write(file: &Path, values: &BTreeMap<String, String>) -> std::io::Result<()> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let text: String = values
        .iter()
        .map(|(key, value)| format!("{key} = {value}\n"))
        .collect();
    let new = file.with_extension("new");
    std::fs::write(&new, text)?;
    std::fs::rename(&new, file)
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

    #[test]
    fn a_change_that_cannot_be_written_is_not_made() {
        let dir = std::env::temp_dir().join(format!("patina-settings-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut s = Settings {
            file: Some(dir.join("settings")),
            values: BTreeMap::new(),
        };
        s.try_set("ai", "on").unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join("settings")).unwrap(),
            "ai = on\n"
        );
        // A folder where the new file would go: writing fails, also for root.
        std::fs::create_dir(dir.join("settings.new")).unwrap();
        assert!(s.try_set("ai", "off").is_err());
        assert_eq!(s.get("ai"), Some("on"));
        // For the rest the choice holds until Patina quits.
        s.set("theme", "Mint");
        assert_eq!(s.get("theme"), Some("Mint"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
