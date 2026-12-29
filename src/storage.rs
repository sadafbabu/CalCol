use gloo_storage::{LocalStorage, Storage};
use serde::{Deserialize, Serialize};

const HISTORY_KEY: &str = "calcol.history.v1";
const MEMORY_KEY: &str = "calcol.memory.v1";
const MAX_HISTORY: usize = 60;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub expression: String,
    pub result: String,
    pub mode: String,
}

pub fn load_history() -> Vec<HistoryEntry> {
    LocalStorage::get::<Vec<HistoryEntry>>(HISTORY_KEY).unwrap_or_default()
}

pub fn save_history(entries: &[HistoryEntry]) {
    let slice = if entries.len() > MAX_HISTORY {
        &entries[..MAX_HISTORY]
    } else {
        entries
    };
    let _ = LocalStorage::set(HISTORY_KEY, slice);
}

pub fn load_memory() -> f64 {
    LocalStorage::get::<f64>(MEMORY_KEY).unwrap_or(0.0)
}

pub fn save_memory(value: f64) {
    let _ = LocalStorage::set(MEMORY_KEY, value);
}
