use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Configuration data persisted to disk.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct ConfigData {
    url: String,
    /// Base64-encoded token (lightweight obfuscation, NOT secure encryption)
    #[serde(default)]
    token_base64: Option<String>,
}

/// Manages GitLab URL and Personal Access Token persistence.
///
/// Storage: JSON config file in the OS config directory.
/// Token is stored with base64 obfuscation — this is NOT encryption,
/// it only prevents casual browsing of the config file.
pub struct ConfigManager {
    config_path: PathBuf,
}

impl ConfigManager {
    /// Create a new ConfigManager with the platform-appropriate config path.
    ///
    /// Config directory:
    /// - Windows: `%APPDATA%/tes/`
    /// - macOS:   `~/Library/Application Support/tes/`
    /// - Linux:   `~/.config/tes/`
    pub fn new() -> Self {
        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("tes");

        ConfigManager {
            config_path: config_dir.join("config.json"),
        }
    }

    /// Save URL and Token to the config file.
    ///
    /// The Token is base64-encoded for lightweight obfuscation.
    pub fn save(&self, url: &str, token: &str) -> Result<(), String> {
        let config = ConfigData {
            url: url.to_string(),
            token_base64: Some(BASE64.encode(token.as_bytes())),
        };

        // Ensure parent directory exists
        if let Some(parent) = self.config_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("创建配置目录失败: {}", e))?;
        }

        let json = serde_json::to_string_pretty(&config)
            .map_err(|e| format!("序列化配置失败: {}", e))?;
        fs::write(&self.config_path, json)
            .map_err(|e| format!("写入配置文件失败: {}", e))?;

        Ok(())
    }

    /// Load URL and Token from the config file.
    ///
    /// Returns `(url, token)` on success, or `Err` if the file doesn't exist
    /// or is corrupt.
    pub fn load(&self) -> Result<(String, String), String> {
        if !self.config_path.exists() {
            return Err("配置文件不存在".to_string());
        }

        let json = fs::read_to_string(&self.config_path)
            .map_err(|e| format!("读取配置文件失败: {}", e))?;

        let config: ConfigData = serde_json::from_str(&json)
            .map_err(|e| format!("解析配置文件失败: {}", e))?;

        let token = match config.token_base64 {
            Some(encoded) => {
                let decoded = BASE64
                    .decode(encoded.as_bytes())
                    .map_err(|e| format!("解码 Token 失败: {}", e))?;
                String::from_utf8(decoded).map_err(|e| format!("Token 解码结果无效: {}", e))?
            }
            None => return Err("配置文件中未找到 Token".to_string()),
        };

        Ok((config.url, token))
    }

    /// Delete the config file.
    pub fn clear(&self) -> Result<(), String> {
        if self.config_path.exists() {
            fs::remove_file(&self.config_path)
                .map_err(|e| format!("删除配置文件失败: {}", e))?;
        }
        Ok(())
    }

    /// Return the config directory path (for cache files, etc.).
    pub fn config_dir(&self) -> PathBuf {
        self.config_path
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."))
            .to_path_buf()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_save_and_load() {
        let tmp = std::env::temp_dir().join("tes_test_config");
        let mgr = ConfigManager {
            config_path: tmp.join("config.json"),
        };

        // Clean up any previous test data
        let _ = fs::remove_file(&mgr.config_path);

        mgr.save("https://gitlab.example.com", "test-token-123")
            .unwrap();

        let (url, token) = mgr.load().unwrap();
        assert_eq!(url, "https://gitlab.example.com");
        assert_eq!(token, "test-token-123");

        // Clean up
        let _ = fs::remove_file(&mgr.config_path);
    }

    #[test]
    fn test_clear() {
        let tmp = std::env::temp_dir().join("tes_test_clear");
        let mgr = ConfigManager {
            config_path: tmp.join("config.json"),
        };

        let _ = fs::remove_file(&mgr.config_path);
        mgr.save("https://gitlab.example.com", "token").unwrap();
        assert!(mgr.config_path.exists());

        mgr.clear().unwrap();
        assert!(!mgr.config_path.exists());
    }

    #[test]
    fn test_load_nonexistent() {
        let mgr = ConfigManager {
            config_path: std::env::temp_dir().join("tes_nonexistent").join("config.json"),
        };
        assert!(mgr.load().is_err());
    }
}