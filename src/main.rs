use std::path::{Path, PathBuf};

use walkdir::WalkDir;
use whoami::Platform;


fn reverse_dir(dir: PathBuf) -> Option<PathBuf>{
    dir.parent().map(Path::to_path_buf)
}


fn walk_directories(path: &PathBuf) -> Result<(), walkdir::Error> {
    for entries in WalkDir::new(path).max_depth(1) {
        let entry = entries?;
        println!("{:?}", entry.file_name())
    }
    Ok(())
}


fn about() -> PathBuf {
    let username =  whoami::username().expect("Failed to get username");
    let pltfm = whoami::platform();
    match pltfm {
        Platform::Linux => PathBuf::from(format!("/home/{}", username)),
        Platform::Windows => PathBuf::from(format!("C:\\Users\\{}", username)),
        _=> PathBuf::from("Not found")
    }
}

fn main() -> Result<(), walkdir::Error> {
    
    let path = &about();
    

    
    walk_directories(path)?;
    Ok(())
}
