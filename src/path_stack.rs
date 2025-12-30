use std::{collections::HashMap, path::PathBuf, path::Path};
use chrono::{FixedOffset, DateTime, Utc};

pub struct PathStack {
    paths: HashMap<PathBuf, usize>,
    total_bytes: usize,
    last_archive: DateTime<FixedOffset>,
}

impl PathStack {
    pub fn new() -> Self {
        
        Self {
            paths: HashMap::new(),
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
        self.paths.insert(path, file_size);
        Ok(())
    }

    pub fn flush(&mut self) {
        self.total_bytes = 0;
        self.last_archive = Self::update_timezone();
        self.paths.clear();
    }

    // move elem here, as elem can be destoyed afterwards
    pub fn remove_elem(&mut self, elem: PathBuf) {
        if let Some(size) = self.paths.get(&elem) {
            self.total_bytes -=  size;
            self.paths.remove(&elem);
        }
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
