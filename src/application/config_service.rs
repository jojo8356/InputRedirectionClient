use crate::domain::models::AppConfig;
use crate::ports::settings_port::SettingsPort;

/// Manages loading and saving of application configuration.
pub struct ConfigService {
    store: Box<dyn SettingsPort>,
    config: AppConfig,
}

impl ConfigService {
    pub fn new(store: Box<dyn SettingsPort>) -> Self {
        let config = store.load();
        Self { store, config }
    }

    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    pub fn config_mut(&mut self) -> &mut AppConfig {
        &mut self.config
    }

    #[allow(dead_code)]
    pub fn set_config(&mut self, config: AppConfig) {
        self.config = config;
    }

    pub fn save(&self) {
        self.store.save(&self.config);
    }
}
