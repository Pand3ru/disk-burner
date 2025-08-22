use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogMode {
    Debug,
    Normal,
    None
}

#[derive(Debug, Deserialize)]
pub struct Settings {
    use_encryption: bool,
    use_push_notification: bool,
    log_mode: LogMode,
    #[serde(deserialize_with = "parse_memory_limit")]
    memory_limit: usize,
    cd_mounting_path: String,
}

#[derive(Debug, Deserialize)]
pub struct GPG {
    gpg_pub_key_file_path: String,
}

#[derive(Debug, Deserialize)]
pub struct PushNotificationSettings {
    push_over_api_token: String,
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

        Ok(())
    }
}
