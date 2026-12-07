use std::{path::{PathBuf, Path}, env};

pub fn reverse_dir(dir: &Path) -> Option<PathBuf> {
    match dir.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => {
            Some(parent.to_path_buf())
        }
        _ => Some(PathBuf::from("./")),
    }
}

// Get the current directory path
// Returns a Pathbuf
pub fn current_dir_path() -> PathBuf {
    env::current_dir().expect("couldnt get current dir") 
}