use std::fs;
use std::path::PathBuf;

use crate::domain::models::AppConfig;
use crate::ports::settings_port::SettingsPort;

pub struct FileSettingsStore {
    path: PathBuf,
}

impl FileSettingsStore {
    pub fn new() -> Self {
        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("input-redirection-client");
        Self {
            path: config_dir.join("config.toml"),
        }
    }
}

impl SettingsPort for FileSettingsStore {
    fn load(&self) -> AppConfig {
        match fs::read_to_string(&self.path) {
            Ok(contents) => toml::from_str(&contents).unwrap_or_default(),
            Err(_) => AppConfig::default(),
        }
    }

    fn save(&self, config: &AppConfig) {
        if let Some(parent) = self.path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(contents) = toml::to_string_pretty(config) {
            let _ = fs::write(&self.path, contents);
        }
    }
}
