use std::path::{Path, PathBuf};
use whoami::Platform;

pub fn about() -> PathBuf {
    let username = whoami::username().expect("Failed to get username");
    let pltfm = whoami::platform();
    match pltfm {
        Platform::Linux => PathBuf::from(format!("/home/{}", username)),
        Platform::Windows => PathBuf::from(format!("C:\\Users\\{}", username)),
        _ => PathBuf::from("Not found"),
    }
}

pub fn reverse_dir(dir: &Path) -> Option<PathBuf> {
    dir.parent().map(Path::to_path_buf)
}
