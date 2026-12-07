use std::path::PathBuf;
use walkdir::WalkDir;

#[derive(Debug)]
pub struct Entry {
    pub path: PathBuf,
}

struct Loader {
    list: Vec<Entry>,
}

impl Loader {
    pub fn new() -> Self {
        Self { list: Vec::new() }
    }
    
    pub fn walk_directories(&mut self, path: &PathBuf) -> Result<(), walkdir::Error> {
        for entries in WalkDir::new(path).max_depth(1) {
            let entry = entries?;
    
            let file_name = entry.file_name()
                .to_string_lossy()
                .to_string();
    
            let res =  self.list.push(Entry { path: PathBuf::from(file_name) });
    
            println!("{:?}", res);
        }
    
        Ok(())
    }
}