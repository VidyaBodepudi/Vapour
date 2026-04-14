use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::error::{TajError, TajResult};
use crate::types::VaporLevel;

// ═══════════════════════════════════════════════════════════════════
//  Top-Level Config
// ═══════════════════════════════════════════════════════════════════

/// Root configuration for Vapor.
///
/// Loaded from `~/.vapor/config.toml`, with CLI and env var overrides.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub proxy: ProxyConfig,

    #[serde(default)]
    pub compress: CompressConfig,

    #[serde(default)]
    pub vapor: VaporConfig,

    #[serde(default)]
    pub metrics: MetricsConfig,

    #[serde(default)]
    pub logging: LoggingConfig,
}

impl Config {
    /// Load config from the default path (`~/.vapor/config.toml`).
    /// Returns defaults if the file doesn't exist.
    pub fn load_default() -> TajResult<Self> {
        let path = Self::default_path()?;
        if path.exists() {
            Self::load(&path)
        } else {
            Ok(Self::default())
        }
    }

    /// Load config from a specific path.
    pub fn load(path: &Path) -> TajResult<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| TajError::Config(format!("Failed to read {}: {}", path.display(), e)))?;
        let config: Config = toml::from_str(&content)
            .map_err(|e| TajError::Config(format!("Failed to parse config: {}", e)))?;
        Ok(config)
    }

    /// Save config to a specific path (creates parent dirs).
    pub fn save(&self, path: &Path) -> TajResult<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)
            .map_err(|e| TajError::Config(format!("Failed to serialize config: {}", e)))?;
        std::fs::write(path, content)?;
        Ok(())
    }

    /// Default config file path: `~/.vapor/config.toml`
    pub fn default_path() -> TajResult<PathBuf> {
        let home = dirs_path()?;
        Ok(home.join("config.toml"))
    }

    /// Default data directory: `~/.vapor/`
    pub fn data_dir() -> TajResult<PathBuf> {
        dirs_path()
    }

    /// Set a config value by dotted key path (e.g., "vapor.level").
    pub fn set_value(&mut self, key: &str, value: &str) -> TajResult<()> {
        match key {
            // Proxy
            "proxy.listen" => self.proxy.listen = value.to_string(),
            "proxy.max_body_size" => self.proxy.max_body_size = value.to_string(),

            // Compress
            "compress.enabled" => {
                self.compress.enabled = parse_bool(value, key)?;
            }
            "compress.tier1" => {
                self.compress.tier1 = parse_bool(value, key)?;
            }
            "compress.tier2" => {
                self.compress.tier2 = parse_bool(value, key)?;
            }
            "compress.tier3" => {
                self.compress.tier3 = parse_bool(value, key)?;
            }
            "compress.delta_cache" => {
                self.compress.delta_cache = parse_bool(value, key)?;
            }
            "compress.tool_routing" => {
                self.compress.tool_routing = parse_bool(value, key)?;
            }
            "compress.user_input_preprocessing" => {
                self.compress.user_input_preprocessing = parse_bool(value, key)?;
            }
            "compress.living_context" => {
                self.compress.living_context = parse_bool(value, key)?;
            }
            "compress.embedded_model" => {
                self.compress.embedded_model = value.to_string();
            }

            // Vapor
            "vapor.enabled" => {
                self.vapor.enabled = parse_bool(value, key)?;
            }
            "vapor.level" => {
                self.vapor.level = parse_vapor_level(value)?;
            }
            "vapor.inject_stop_sequences" => {
                self.vapor.inject_stop_sequences = parse_bool(value, key)?;
            }
            "vapor.inject_max_tokens" => {
                self.vapor.inject_max_tokens = parse_bool(value, key)?;
            }
            "vapor.inject_frequency_penalty" => {
                self.vapor.inject_frequency_penalty = parse_bool(value, key)?;
            }
            "vapor.model_tuning" => {
                self.vapor.model_tuning = parse_bool(value, key)?;
            }

            // Metrics
            "metrics.enabled" => {
                self.metrics.enabled = parse_bool(value, key)?;
            }
            "metrics.db_path" => {
                self.metrics.db_path = value.to_string();
            }

            // Logging
            "logging.level" => {
                self.logging.level = value.to_string();
            }

            _ => {
                return Err(TajError::ConfigInvalid {
                    key: key.to_string(),
                    reason: format!("Unknown config key: '{}'", key),
                });
            }
        }
        Ok(())
    }
}

// ═══════════════════════════════════════════════════════════════════
//  Sub-configs
// ═══════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyConfig {
    #[serde(default = "default_listen")]
    pub listen: String,

    #[serde(default = "default_max_body_size")]
    pub max_body_size: String,
}

impl Default for ProxyConfig {
    fn default() -> Self {
        Self {
            listen: default_listen(),
            max_body_size: default_max_body_size(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompressConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,

    #[serde(default = "default_true")]
    pub tier1: bool,

    #[serde(default = "default_true")]
    pub tier2: bool,

    #[serde(default)]
    pub tier3: bool,

    #[serde(default = "default_none_str")]
    pub embedded_model: String,

    #[serde(default = "default_true")]
    pub delta_cache: bool,

    #[serde(default = "default_true")]
    pub tool_routing: bool,

    #[serde(default = "default_true")]
    pub user_input_preprocessing: bool,

    #[serde(default = "default_true")]
    pub living_context: bool,
}

impl Default for CompressConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            tier1: true,
            tier2: true,
            tier3: false,
            embedded_model: "none".to_string(),
            delta_cache: true,
            tool_routing: true,
            user_input_preprocessing: true,
            living_context: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaporConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,

    #[serde(default)]
    pub level: VaporLevel,

    #[serde(default = "default_true")]
    pub inject_stop_sequences: bool,

    #[serde(default)]
    pub inject_max_tokens: bool,

    #[serde(default)]
    pub inject_frequency_penalty: bool,

    #[serde(default = "default_true")]
    pub model_tuning: bool,
}

impl Default for VaporConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            level: VaporLevel::Adaptive,
            inject_stop_sequences: true,
            inject_max_tokens: false,
            inject_frequency_penalty: false,
            model_tuning: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,

    #[serde(default = "default_db_path")]
    pub db_path: String,
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            db_path: default_db_path(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    #[serde(default = "default_log_level")]
    pub level: String,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: default_log_level(),
        }
    }
}

// ═══════════════════════════════════════════════════════════════════
//  Default value helpers
// ═══════════════════════════════════════════════════════════════════

fn default_listen() -> String {
    "127.0.0.1:8080".to_string()
}

fn default_max_body_size() -> String {
    "10MB".to_string()
}

fn default_true() -> bool {
    true
}

fn default_none_str() -> String {
    "none".to_string()
}

fn default_db_path() -> String {
    "~/.vapor/metrics.db".to_string()
}

fn default_log_level() -> String {
    "info".to_string()
}

fn dirs_path() -> TajResult<PathBuf> {
    let home = std::env::var("HOME")
        .map_err(|_| TajError::Config("HOME environment variable not set".to_string()))?;
    Ok(PathBuf::from(home).join(".vapor"))
}

fn parse_bool(value: &str, key: &str) -> TajResult<bool> {
    match value.to_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err(TajError::ConfigInvalid {
            key: key.to_string(),
            reason: format!("Expected boolean, got '{}'", value),
        }),
    }
}

fn parse_vapor_level(value: &str) -> TajResult<VaporLevel> {
    match value.to_lowercase().as_str() {
        "off" => Ok(VaporLevel::Off),
        "l1" => Ok(VaporLevel::L1),
        "l2" => Ok(VaporLevel::L2),
        "l3" => Ok(VaporLevel::L3),
        "adaptive" => Ok(VaporLevel::Adaptive),
        _ => Err(TajError::ConfigInvalid {
            key: "vapor.level".to_string(),
            reason: format!("Expected off|l1|l2|l3|adaptive, got '{}'", value),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.proxy.listen, "127.0.0.1:8080");
        assert!(config.compress.enabled);
        assert!(config.vapor.enabled);
        assert_eq!(config.vapor.level, VaporLevel::Adaptive);
    }

    #[test]
    fn test_set_value() {
        let mut config = Config::default();
        config.set_value("vapor.level", "l2").unwrap();
        assert_eq!(config.vapor.level, VaporLevel::L2);

        config.set_value("compress.enabled", "false").unwrap();
        assert!(!config.compress.enabled);
    }

    #[test]
    fn test_set_invalid_key() {
        let mut config = Config::default();
        assert!(config.set_value("nonexistent.key", "value").is_err());
    }

    #[test]
    fn test_roundtrip_toml() {
        let config = Config::default();
        let serialized = toml::to_string_pretty(&config).unwrap();
        let deserialized: Config = toml::from_str(&serialized).unwrap();
        assert_eq!(deserialized.proxy.listen, config.proxy.listen);
        assert_eq!(deserialized.vapor.level, config.vapor.level);
    }
}
