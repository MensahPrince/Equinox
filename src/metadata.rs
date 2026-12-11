use crate::navigation::resolve_dir;
use std::fs::{self};
use std::path::PathBuf;

pub fn get_metadata(name: &str, path: PathBuf) -> std::io::Result<()> {
    let mut final_dir = resolve_dir(path);
    final_dir.push(name);

    fs::metadata(final_dir)?;

    Ok(())
}
