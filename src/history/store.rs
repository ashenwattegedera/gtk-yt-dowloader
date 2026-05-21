use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::history::model::{FileState, HistoryEntry, HistoryMode};

pub struct HistoryStore {
    path: PathBuf,
    entries: Vec<HistoryEntry>,
}

impl HistoryStore {
    pub fn load() -> Self {
        let path = history_file_path();
        let entries = read_entries(&path).unwrap_or_default();
        Self { path, entries }
    }

    pub fn entries(&self) -> &[HistoryEntry] {
        &self.entries
    }

    pub fn add_entry(&mut self, entry: HistoryEntry) {
        self.entries.insert(0, entry);
        let _ = self.save();
    }

    pub fn refresh_file_states(&mut self) -> bool {
        let mut changed = false;
        for entry in &mut self.entries {
            if let Some(path) = &entry.file_path {
                let exists = Path::new(path).exists();
                let new_state = if exists {
                    FileState::Present
                } else {
                    FileState::Missing
                };
                if entry.file_state != new_state {
                    entry.file_state = new_state;
                    changed = true;
                }
            }
        }

        if changed {
            let _ = self.save();
        }
        changed
    }

    pub fn create_entry(
        url: String,
        mode: HistoryMode,
        output_dir: String,
        file_path: Option<String>,
    ) -> HistoryEntry {
        let created_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let file_state = match file_path.as_deref() {
            Some(path) if Path::new(path).exists() => FileState::Present,
            Some(_) => FileState::Missing,
            None => FileState::Unknown,
        };

        HistoryEntry {
            id: format!("{}-{}", created_at, output_dir),
            url,
            mode,
            output_dir,
            file_path,
            created_at,
            file_state,
        }
    }

    fn save(&self) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            if let Err(err) = fs::create_dir_all(parent) {
                return Err(err.to_string());
            }
        }

        let data = serde_json::to_string_pretty(&self.entries).map_err(|err| err.to_string())?;
        fs::write(&self.path, data).map_err(|err| err.to_string())?;
        Ok(())
    }
}

fn read_entries(path: &Path) -> Option<Vec<HistoryEntry>> {
    let data = fs::read_to_string(path).ok()?;
    serde_json::from_str(&data).ok()
}

fn history_file_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));

    base.join("ytgtk").join("history.json")
}
