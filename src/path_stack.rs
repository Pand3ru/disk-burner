use std::path::PathBuf;

pub struct PathStack {
    paths: Vec<PathBuf>,
}

impl PathStack {
    pub fn new() -> Self {
        Self {
            paths: Vec::new()
        }
    }
    
    pub fn push(&mut self, path: PathBuf) {
        self.paths.push(path);
    }
    
    pub fn pop(&mut self) -> Option<PathBuf> {
        self.paths.pop()
    }
    
    pub fn flush(&mut self) {
        self.paths.clear();
    }
    
    pub fn flush_and_return(&mut self) -> Vec<PathBuf> {
        std::mem::take(&mut self.paths)
    }
    
    pub fn len(&self) -> usize {
        self.paths.len()
    }
}
