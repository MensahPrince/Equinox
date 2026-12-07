use std::{path::PathBuf};
use whoami::Platform;

pub fn about() -> PathBuf {
    let username = whoami::username().expect("Failed to get username");
    let pltfm = whoami::platform();
    match pltfm {
        Platform::Linux => PathBuf::from(format!("/home/{}", username)),
        Platform::Windows => PathBuf::from(format!("C:\\Users\\{}", username)),
        Platform::Ios => PathBuf::from(format!("/Users/{}", username)),
        _ => PathBuf::from("Not found"),
    }
}

