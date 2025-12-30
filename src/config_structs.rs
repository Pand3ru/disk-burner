use serde::{Deserialize};
use config::{Config, File};
use std::{path::PathBuf, env, fs};

#[derive(Debug, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum LogMode {
    Debug = 0,
    Normal = 1,
    None = 2
}

#[derive(Debug, Deserialize)]
pub struct Settings {
    use_encryption: bool,
    use_push_notification: bool,
    log_mode: LogMode,
    #[serde(deserialize_with = "parse_memory_limit")]
    memory_limit: usize,
    cd_mounting_path: String,
    watching_paths: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct GPG {
    gpg_pub_key_file_path: String,
}

#[derive(Debug, Deserialize)]
pub struct PushNotificationSettings {
    push_over_api_token: String,
    push_over_token: String,
}

pub fn parse_memory_limit<'de, D>(deserializer: D) -> Result<usize, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    let s = s.trim();

    let (num_part, unit) = s
        .chars()
        .partition::<String, _>(|c| c.is_digit(10));

    let value: usize = num_part.parse().map_err(serde::de::Error::custom)?;

    let multiplier = match unit.trim().to_lowercase().as_str() {
        "g" => 1024 * 1024 * 1024,
        "m" => 1024 * 1024,
        "k" => 1024,
        "" => 1,
        other => return Err(serde::de::Error::custom(format!("Unknown memory unit: {}", other))),
    };

    Ok(value * multiplier)
}


#[derive(Debug, Deserialize)]
pub struct ConfigFile {
    settings: Settings,
    gpg: GPG,
    push_notification_settings: PushNotificationSettings,
}

impl ConfigFile {
    fn validate(&self) -> Result<(), String> {
        if self.settings.use_encryption && self.gpg.gpg_pub_key_file_path.is_empty() {
            return Err("GPG encryption enabled, but gpg_pub_key_file_path is empty".into());
        }

        if self.settings.use_push_notification && self.push_notification_settings.push_over_api_token.is_empty() {
            return Err("Push Notifications enabled, but push_over_api_token is empty".into());
        }

        if self.settings.watching_paths.is_empty() {
            return Err("You may specify at least one watching path".into());
        }

        Ok(())
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn gpg(&self) -> &GPG {
        &self.gpg
    }

    pub fn push(&self) -> &PushNotificationSettings {
        &self.push_notification_settings
    }

    fn get_config_path() -> PathBuf {
        let mut conf_path = PathBuf::from(env::var("HOME").expect("HOME env variable not set"));
        conf_path.push(".config/burner");

        if !conf_path.exists() {
            fs::create_dir_all(&conf_path).expect("Unable to create config directory");
        }

        conf_path.push("config.toml");

        if !conf_path.exists() {
            let template = r#"
    [settings]
    use_encryption = false
    use_push_notification = false
    log_mode = "debug"
    memory_limit = "20G"
    cd_mounting_path = "/mnt/cdrom"
    watching_paths = ["/your/cat-pictures/"]

    [gpg]
    gpg_pub_key_file_path = ""

    [push_notification_settings]
    push_over_api_token = ""
    push_over_user = ""
            "#;
            fs::write(&conf_path, template).expect("Unable to create config template");
            println!("Template created at {:?}", conf_path);
        }
        conf_path
    }

    pub fn get_config() -> Self {
        let conf_path: PathBuf = Self::get_config_path();

        let settings = Config::builder()
            .add_source(File::from(conf_path))
            .build()
            .expect("Cannot build config");

        let cfg: Self = settings.try_deserialize().expect("Cannot deserialize config");
        
        cfg.validate().expect("Config validation failed");

        cfg
    }
}

impl Settings {
    pub fn use_encryption(&self) -> bool {
        self.use_encryption
    }

    pub fn use_push_notification(&self) -> bool {
        self.use_push_notification
    }

    pub fn log_mode(&self) -> &LogMode {
        &self.log_mode
    }

    pub fn memory_limit(&self) -> usize {
        self.memory_limit
    }

    pub fn cd_mounting_path(&self) -> &str {
        &self.cd_mounting_path
    }
    
    pub fn watching_paths(&self) -> &[String] {
        &self.watching_paths
    }
}

impl GPG {
    pub fn gpg_pub_key_file_path(&self) -> &str {
        &self.gpg_pub_key_file_path
    }
}

impl PushNotificationSettings {
    pub fn push_over_api_token(&self) -> &str {
        &self.push_over_api_token
    }

    pub fn push_over_token(&self) -> &str {
        &self.push_over_token
    }
}
