use std::path::PathBuf;
use std::{env, io};

use std::path::{Path};

pub fn reverse_dir(dir: &Path) -> Option<PathBuf> {
    let parent = dir.parent()?;

    if parent.as_os_str().is_empty() || parent == dir {
        return None;
    }

    Some(parent.to_path_buf())
}

// Get the current directory path
// Returns a Pathbuf
pub fn current_dir_path() -> PathBuf {
    env::current_dir().expect("couldnt get current dir")
}

// Returns `path`, or the current directory if `path` is empty
pub fn resolve_dir(path: PathBuf) -> PathBuf {
    if path.as_os_str().is_empty() {
        current_dir_path()
    } else {
        path
    }
}

//Accepts a path param as Pathbuf and navigates to it
pub fn change_dir(path: PathBuf) -> io::Result<()> {
    if !path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Directory does not exist",
        ));
    }

    if !path.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotADirectory,
            "Destination is not a directory",
        ));
    }

    env::set_current_dir(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_change_dir() {
        let path = PathBuf::from("./");
        let result = change_dir(path);
        assert!(result.is_ok());
    }

    #[test]
    fn test_change_dir_invalid() {
        let path = PathBuf::from("./this/path/does/not/exist");
        let result = change_dir(path);
        assert!(result.is_err());
    }

    //test the function reverse_dir when  there is an ancestor in the path
    #[test]
    fn test_reverse_dir() {
        let path = PathBuf::from("/home/warhammer");

        assert_eq!(reverse_dir(&path), Some(PathBuf::from("/home")));
    }

    #[test]
    fn test_reverse_dir_root() {
        let path = PathBuf::from("/");

        assert_eq!(reverse_dir(&path), None);
    }

    
}
