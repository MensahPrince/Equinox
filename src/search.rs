use crate::navigation::resolve_dir;
use std::path::PathBuf;
use walkdir::WalkDir;

// Finds entries under `path` (current directory if empty) whose file name
// contains `query`, case-insensitively. Searches subdirectories when
// `recursive` is true, otherwise only direct children. Entries that can't be
// read (permissions, broken links) are skipped rather than failing the search.
pub fn search(query: &str, path: PathBuf, recursive: bool) -> Vec<PathBuf> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }

    let root = resolve_dir(path);
    let max_depth = if recursive { usize::MAX } else { 1 };

    WalkDir::new(root)
        .min_depth(1)
        .max_depth(max_depth)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .to_lowercase()
                .contains(&query)
        })
        .map(|entry| entry.into_path())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};

    fn temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("equinox_search_{}_{}", label, std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn test_search_case_insensitive() {
        let dir = temp_dir("case");
        File::create(dir.join("Report.TXT")).unwrap();
        File::create(dir.join("other.md")).unwrap();

        let results = search("report", dir.clone(), false);
        assert_eq!(results, vec![dir.join("Report.TXT")]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn test_search_recursive() {
        let dir = temp_dir("recursive");
        fs::create_dir_all(dir.join("a/b")).unwrap();
        File::create(dir.join("a/b/notes.txt")).unwrap();

        assert!(search("notes", dir.clone(), false).is_empty());
        assert_eq!(search("notes", dir.clone(), true), vec![dir.join("a/b/notes.txt")]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn test_search_empty_query() {
        let dir = temp_dir("empty");
        File::create(dir.join("f.txt")).unwrap();

        assert!(search("  ", dir.clone(), true).is_empty());
        fs::remove_dir_all(dir).unwrap();
    }
}
