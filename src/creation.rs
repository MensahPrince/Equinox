use crate::navigation::resolve_dir;
use std::{
    fs::{self, File},
    path::PathBuf,
};

pub fn create_file(name: &str, path: PathBuf) -> std::io::Result<()> {
    let mut final_path = resolve_dir(path);
    final_path.push(name);

    File::options()
        .write(true)
        .create_new(true)
        .open(final_path)?;

    Ok(())
}

pub fn create_dir(name: &str, path: PathBuf) -> std::io::Result<()> {
    let mut final_path = resolve_dir(path);
    final_path.push(name);

    fs::create_dir(final_path)
}
