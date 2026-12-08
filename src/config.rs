use crate::error::{ComponentError, Result};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub enabled: bool,
    pub log_level: String,
    pub height: u32,
    pub position: String,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            log_level: "info".to_string(),
            height: 36,
            position: "top".to_string(),
        }
    }
}
impl Config {
    pub fn validate(&self) -> Result<()> {
        if self.log_level.is_empty() {
            return Err(ComponentError::Config(
                "log_level cannot be empty".to_string(),
            ));
        }
        Ok(())
    }
    /// Load configuration from a TOML file; missing or malformed files
    /// are errors — use `Config::default()` for defaults.
    pub fn from_file(path: &str) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| ComponentError::Config(format!("cannot read {path}: {e}")))?;
        let config: Self = toml::from_str(&content)
            .map_err(|e| ComponentError::Config(format!("invalid TOML in {path}: {e}")))?;
        config.validate()?;
        Ok(config)
    }

    /// Serialize this configuration as TOML.
    pub fn to_file(&self, path: &str) -> Result<()> {
        let content = toml::to_string_pretty(self)
            .map_err(|e| ComponentError::Config(format!("cannot serialize config: {e}")))?;
        std::fs::write(path, content)?;
        Ok(())
    }
}
