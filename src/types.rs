use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug)]
pub struct Entry {
    pub path: PathBuf,
}

#[derive(Debug, Default)]
pub struct Loader {
    pub list: Vec<Entry>,
}

impl Loader {
    pub fn new() -> Self {
        Self::default()
    }

    // Loads the direct children of `path` (not the directory itself)
    pub fn walk_directories(&mut self, path: &Path) -> Result<(), walkdir::Error> {
        self.list.clear();

        for entry in WalkDir::new(path).min_depth(1).max_depth(1) {
            let entry = entry?;
            self.list.push(Entry {
                path: entry.into_path(),
            });
        }

        Ok(())
    }
}
