use crate::config_structs::LogMode;
use crate::config_structs::ConfigFile;

#[derive(PartialEq)]
enum LogType {
    ERROR,
    DEBUG,
    INFO,
}

pub struct LoggingManager {
    lm: LogMode,
}

impl LogType {
    fn to_str(&self) -> String {
        match &self {
            LogType::INFO => String::from("INFO"),
            LogType::ERROR => String::from("ERROR"),
            LogType::DEBUG => String::from("DEBUG"),
        }
    }
}

// TODO: how do singletons work in rust?
impl LoggingManager {

    pub fn init() -> Self {
        Self {
            lm: ConfigFile::get_config().settings().log_mode().clone(),
        }
    }
    
    pub fn info(msg: String) {
        let lm = LoggingManager::init();

        lm.log(&msg, LogType::INFO);
    }

    pub fn debug(&self, msg: String) {
        let _ = &self.log(&msg, LogType::DEBUG);

    }

    pub fn error(&self, msg: String) {
        let _ = &self.log(&msg, LogType::ERROR);
    }

    fn log(&self, msg: &str, log_type: LogType) {
        if self.lm == LogMode::None && log_type != LogType::ERROR {
            return
        }

        if self.lm != LogMode::Debug && log_type == LogType::DEBUG {
            return
        }

        println!("{:?}: {:?}.", log_type.to_str(), msg);
    }
}

