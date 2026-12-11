use crate::search;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Default)]
pub struct Equinox {
    pub current_path: PathBuf,
    pub entries: Vec<PathBuf>,
}

impl Equinox {
    pub fn new_entry() -> Self {
        Self::default()
    }

    // Loads the direct children of `path` (not the directory itself)
    pub fn walk_directories(&mut self, path: &Path) -> Result<(), walkdir::Error> {
        self.entries.clear();

        for entry in WalkDir::new(path).min_depth(1).max_depth(1) {
            let entry = entry?;
            self.entries.push(entry.into_path());
        }

        self.current_path = path.to_path_buf();
        Ok(())
    }

    // Replaces `entries` with matches for `query` under `current_path`
    // and returns how many were found
    pub fn search(&mut self, query: &str, recursive: bool) -> usize {
        self.entries = search::search(query, self.current_path.clone(), recursive);
        self.entries.len()
    }
}
