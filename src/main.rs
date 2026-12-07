mod utils;

use std::path::PathBuf;

use walkdir::WalkDir;
use crate::utils::about;





fn walk_directories(path: &PathBuf) -> Result<(), walkdir::Error> {
    for entries in WalkDir::new(path).max_depth(1) {
        let entry = entries?;
        println!("{:?}", entry.file_name())
    }
    Ok(())
}




fn main() -> Result<(), walkdir::Error> {
    
    let path = &about();
    

    
    walk_directories(path)?;
    Ok(())
}
