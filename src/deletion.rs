use crate::navigation::resolve_dir;
use std::{fs, io, path::PathBuf};

// Deletes the file `name` inside `path` (current directory if `path` is empty)
pub fn delete_file(name: &str, path: PathBuf) -> io::Result<()> {
    let mut final_path = resolve_dir(path);
    final_path.push(name);

    if final_path.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::IsADirectory,
            "Target is a directory, use delete_dir",
        ));
    }

    fs::remove_file(final_path)
}

// Deletes the directory `name` inside `path` and everything in it
pub fn delete_dir(name: &str, path: PathBuf) -> io::Result<()> {
    let mut final_path = resolve_dir(path);
    final_path.push(name);

    if !final_path.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotADirectory,
            "Target is not a directory",
        ));
    }

    fs::remove_dir_all(final_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    fn temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("equinox_del_{}_{}", label, std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn test_delete_file() {
        let dir = temp_dir("file");
        File::create(dir.join("a.txt")).unwrap();

        assert!(delete_file("a.txt", dir.clone()).is_ok());
        assert!(!dir.join("a.txt").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn test_delete_file_missing() {
        let dir = temp_dir("missing");
        assert!(delete_file("nope.txt", dir.clone()).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn test_delete_file_rejects_dir() {
        let dir = temp_dir("rejects");
        fs::create_dir(dir.join("sub")).unwrap();
        assert!(delete_file("sub", dir.clone()).is_err());
        assert!(dir.join("sub").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn test_delete_dir_recursive() {
        let dir = temp_dir("dir");
        fs::create_dir_all(dir.join("sub/nested")).unwrap();
        File::create(dir.join("sub/nested/f.txt")).unwrap();

        assert!(delete_dir("sub", dir.clone()).is_ok());
        assert!(!dir.join("sub").exists());
        fs::remove_dir_all(dir).unwrap();
    }
}
