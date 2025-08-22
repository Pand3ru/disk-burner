use std::path::PathBuf;
use chrono::{FixedOffset, DateTime, Utc};

pub struct PathStack {
    paths: Vec<PathBuf>,
    total_bytes: usize,
    last_archive: DateTime<FixedOffset>,
}

impl PathStack {
    pub fn new() -> Self {
        
        Self {
            paths: Vec::new(),
            total_bytes: 0,
            last_archive: Self::update_timezone(),
        }
    }

    fn update_timezone() -> DateTime<FixedOffset> {
        let utc_time = Utc::now();
        let cet_timezone = FixedOffset::east_opt(3600).expect("Invalid offset");
        utc_time.with_timezone(&cet_timezone)
    }

    pub fn total_bytes(&self) -> usize {
        self.total_bytes
    }
    
 pub fn push(&mut self, path: PathBuf) -> Result<(), String> {
        let metadata = path.metadata().map_err(|e| format!("Failed to read metadata: {}", e))?;
        let file_size = metadata.len() as usize;

        self.total_bytes += file_size;
        self.paths.push(path);
        Ok(())
    }

    pub fn pop(&mut self) -> Option<PathBuf> {
        if let Some(path) = self.paths.pop() {
            if let Ok(metadata) = path.metadata() {
                self.total_bytes -= metadata.len() as usize;
            }
            Some(path)
        } else {
            None
        }
    }
    
    pub fn flush(&mut self) {
        self.total_bytes = 0;
        self.last_archive = Self::update_timezone();
        self.paths.clear();
    }
    
    pub fn flush_and_return(&mut self) -> Vec<PathBuf> {
        self.total_bytes = 0;
        self.last_archive = Self::update_timezone();
        std::mem::take(&mut self.paths)
    }

    pub fn days_passed(&self) -> i64 {
        let now = Self::update_timezone();
        let duration = now.signed_duration_since(self.last_archive);
        duration.num_days()
    }
    
    pub fn len(&self) -> usize {
        self.paths.len()
    }
}
