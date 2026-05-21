use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum HistoryMode {
    Video,
    Audio,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum FileState {
    Present,
    Missing,
    Unknown,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub url: String,
    pub mode: HistoryMode,
    pub output_dir: String,
    pub file_path: Option<String>,
    pub created_at: u64,
    pub file_state: FileState,
}

impl HistoryEntry {
    pub fn display_title(&self) -> String {
        if let Some(path) = &self.file_path {
            if let Some(name) = std::path::Path::new(path).file_name() {
                return name.to_string_lossy().to_string();
            }
        }
        "Unknown file".to_string()
    }
}
