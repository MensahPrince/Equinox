use walkdir::WalkDir;
use std::{path::PathBuf, env};

fn main() -> Result<(), walkdir::Error>{
    fn walk_directories(path: &PathBuf) -> Result<(), walkdir::Error> {
        for entries in WalkDir::new(path).max_depth(1) {
            let entry = entries?;
            println!("{:?}", entry.file_name());
        }
        
        Ok(())
    }

    let path = PathBuf::from("./");
    walk_directories(&path)
}
