use crate::navigation::resolve_dir;
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;

fn already_exists(dest: &Path) -> io::Result<()> {
    if dest.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("{} already exists", dest.display()),
        ));
    }
    Ok(())
}

fn file_name(src: &Path) -> io::Result<&std::ffi::OsStr> {
    src.file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Source has no file name"))
}

// Renames the entry `name` inside `path` to `new_name`. Never overwrites.
pub fn rename(name: &str, new_name: &str, path: PathBuf) -> io::Result<()> {
    let dir = resolve_dir(path);
    let src = dir.join(name);
    let dest = dir.join(new_name);

    if !src.exists() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "Source does not exist"));
    }
    already_exists(&dest)?;

    fs::rename(src, dest)
}

// Copies the file or directory `src` into the directory `dest_dir`,
// keeping its name. Directories are copied recursively. Never overwrites.
pub fn copy(src: &Path, dest_dir: &Path) -> io::Result<PathBuf> {
    let dest = dest_dir.join(file_name(src)?);
    already_exists(&dest)?;

    if src.is_dir() {
        let src_abs = fs::canonicalize(src)?;
        let dest_parent = fs::canonicalize(dest_dir)?;
        if dest_parent.starts_with(&src_abs) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Cannot copy a directory into itself",
            ));
        }

        for entry in WalkDir::new(src) {
            let entry = entry.map_err(io::Error::other)?;
            let rel = entry.path().strip_prefix(src).map_err(io::Error::other)?;
            let target = dest.join(rel);

            if entry.file_type().is_dir() {
                fs::create_dir_all(&target)?;
            } else {
                fs::copy(entry.path(), &target)?;
            }
        }
    } else {
        fs::copy(src, &dest)?;
    }

    Ok(dest)
}

// Moves the file or directory `src` into the directory `dest_dir`,
// keeping its name. Falls back to copy + delete across filesystems.
pub fn move_path(src: &Path, dest_dir: &Path) -> io::Result<PathBuf> {
    let dest = dest_dir.join(file_name(src)?);
    already_exists(&dest)?;

    match fs::rename(src, &dest) {
        Ok(()) => Ok(dest),
        Err(e) if e.kind() == io::ErrorKind::CrossesDevices => {
            copy(src, dest_dir)?;
            if src.is_dir() {
                fs::remove_dir_all(src)?;
            } else {
                fs::remove_file(src)?;
            }
            Ok(dest)
        }
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;

    fn temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("equinox_ops_{}_{}", label, std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn test_rename() {
        let dir = temp_dir("rename");
        File::create(dir.join("old.txt")).unwrap();

        assert!(rename("old.txt", "new.txt", dir.clone()).is_ok());
        assert!(!dir.join("old.txt").exists());
        assert!(dir.join("new.txt").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn test_rename_no_overwrite() {
        let dir = temp_dir("rename_ow");
        File::create(dir.join("a.txt")).unwrap();
        File::create(dir.join("b.txt")).unwrap();

        assert!(rename("a.txt", "b.txt", dir.clone()).is_err());
        assert!(dir.join("a.txt").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn test_copy_file() {
        let dir = temp_dir("copy_file");
        fs::create_dir(dir.join("dest")).unwrap();
        File::create(dir.join("f.txt")).unwrap().write_all(b"hi").unwrap();

        let out = copy(&dir.join("f.txt"), &dir.join("dest")).unwrap();
        assert_eq!(fs::read(out).unwrap(), b"hi");
        assert!(dir.join("f.txt").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn test_copy_dir_recursive() {
        let dir = temp_dir("copy_dir");
        fs::create_dir_all(dir.join("src/nested")).unwrap();
        fs::create_dir(dir.join("dest")).unwrap();
        File::create(dir.join("src/nested/f.txt")).unwrap();

        copy(&dir.join("src"), &dir.join("dest")).unwrap();
        assert!(dir.join("dest/src/nested/f.txt").exists());
        assert!(dir.join("src/nested/f.txt").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn test_copy_dir_into_itself() {
        let dir = temp_dir("copy_self");
        fs::create_dir_all(dir.join("src/inner")).unwrap();

        assert!(copy(&dir.join("src"), &dir.join("src/inner")).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn test_move_path() {
        let dir = temp_dir("move");
        fs::create_dir(dir.join("dest")).unwrap();
        File::create(dir.join("f.txt")).unwrap();

        let out = move_path(&dir.join("f.txt"), &dir.join("dest")).unwrap();
        assert!(out.exists());
        assert!(!dir.join("f.txt").exists());
        fs::remove_dir_all(dir).unwrap();
    }
}
