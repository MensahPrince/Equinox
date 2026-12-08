
use crate::navigation::current_dir_path;
use std::{fs::File, path::PathBuf};

pub fn create_file(name: &str, path: PathBuf) -> std::io::Result<()> {
    let mut final_path = if path.as_os_str().is_empty() {
        current_dir_path()
    } else {
        path
    };

    final_path.push(name);

    File::options()
        .write(true)
        .create_new(true)
        .open(final_path)?;

    Ok(())
}
