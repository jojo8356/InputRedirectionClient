use crate::domain::models::AppConfig;

/// Abstraction over persistent settings storage.
pub trait SettingsPort {
    /// Load configuration from persistent storage, or return defaults.
    fn load(&self) -> AppConfig;

    /// Save configuration to persistent storage.
    fn save(&self, config: &AppConfig);
}
