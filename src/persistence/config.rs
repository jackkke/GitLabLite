use crate::error::AppError;
use crate::persistence::{data_dir, legacy_data_dir, migrate_file_if_needed};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const KEYRING_SERVICE: &str = "GitLabLite";
pub const KEYRING_ACCOUNT: &str = "gitlab-token";
const CONFIG_FILE: &str = "config.json";

/// Abstraction over the OS credential store so fallback behavior is testable.
pub trait TokenStore: Send + Sync {
    fn set(&self, token: &str) -> Result<(), AppError>;
    fn get(&self) -> Result<String, AppError>;
    fn delete(&self) -> Result<(), AppError>;
}

/// OS keyring-backed token storage.
pub struct OsKeyring {
    service: String,
    account: String,
}

impl OsKeyring {
    pub fn new(service: &str, account: &str) -> Self {
        Self {
            service: service.to_string(),
            account: account.to_string(),
        }
    }

    fn entry(&self) -> Result<keyring::Entry, AppError> {
        keyring::Entry::new(&self.service, &self.account)
            .map_err(|e| AppError::Io(e.to_string()))
    }
}

impl TokenStore for OsKeyring {
    fn set(&self, token: &str) -> Result<(), AppError> {
        self.entry()?
            .set_password(token)
            .map_err(|e| AppError::Io(e.to_string()))
    }

    fn get(&self) -> Result<String, AppError> {
        self.entry()?
            .get_password()
            .map_err(|e| AppError::Io(e.to_string()))
    }

    fn delete(&self) -> Result<(), AppError> {
        self.entry()?
            .delete_credential()
            .map_err(|e| AppError::Io(e.to_string()))
    }
}

/// Configuration data persisted to disk.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ConfigData {
    #[serde(default)]
    pub url: String,
    /// Base64-encoded token fallback (lightweight obfuscation, NOT encryption)
    #[serde(default)]
    pub token_base64: Option<String>,
    /// Optional saved theme mode ("light" | "dark" | "system")
    #[serde(default)]
    pub theme: Option<String>,
    /// Optional saved language ("zh" | "en")
    #[serde(default)]
    pub language: Option<String>,
}

/// Loaded configuration including resolved token and raw preferences.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedConfig {
    pub url: String,
    pub token: String,
    pub theme: Option<String>,
    pub language: Option<String>,
}

/// Manages GitLab URL/Token and interface preference persistence.
pub struct ConfigManager {
    config_path: PathBuf,
    tokens: Arc<dyn TokenStore>,
}

impl ConfigManager {
    pub fn new() -> Self {
        let dir = data_dir();
        let legacy = legacy_data_dir();
        migrate_file_if_needed(CONFIG_FILE, &dir, &legacy);
        Self {
            config_path: dir.join(CONFIG_FILE),
            tokens: Arc::new(OsKeyring::new(KEYRING_SERVICE, KEYRING_ACCOUNT)),
        }
    }

    /// Construct a manager with an explicit path and token store (used by tests).
    pub fn with_store(config_path: PathBuf, tokens: Arc<dyn TokenStore>) -> Self {
        Self {
            config_path,
            tokens,
        }
    }

    pub fn config_path(&self) -> &Path {
        &self.config_path
    }

    fn read_data(&self) -> Option<ConfigData> {
        let raw = fs::read_to_string(&self.config_path).ok()?;
        serde_json::from_str::<ConfigData>(&raw).ok()
    }

    fn write_data(&self, data: &ConfigData) -> Result<(), AppError> {
        if let Some(parent) = self.config_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| AppError::Io(e.to_string()))?;
        }
        let json = serde_json::to_string_pretty(data)
            .map_err(|e| AppError::Parse(e.to_string()))?;
        fs::write(&self.config_path, json).map_err(|e| AppError::Io(e.to_string()))
    }

    /// Save GitLab URL and Token. Uses the OS keyring when available and
    /// falls back to base64 in the config file otherwise. Existing interface
    /// preferences are preserved.
    pub fn save_credentials(&self, url: &str, token: &str) -> Result<(), AppError> {
        let mut data = self.read_data().unwrap_or_default();
        data.url = url.to_string();
        match self.tokens.set(token) {
            Ok(()) => data.token_base64 = None,
            Err(_) => data.token_base64 = Some(BASE64.encode(token.as_bytes())),
        }
        self.write_data(&data)
    }

    /// Backwards-compatible alias for saving credentials.
    pub fn save(&self, url: &str, token: &str) -> Result<(), AppError> {
        self.save_credentials(url, token)
    }

    /// Load saved URL/Token and raw preference strings.
    ///
    /// Returns `Ok(None)` if no config file exists or no URL is stored.
    /// Corrupt JSON returns `Err(ConfigInvalid)`.
    pub fn load_optional(&self) -> Result<Option<SavedConfig>, AppError> {
        if !self.config_path.exists() {
            return Ok(None);
        }
        let raw = fs::read_to_string(&self.config_path).map_err(|e| AppError::Io(e.to_string()))?;
        let data: ConfigData =
            serde_json::from_str(&raw).map_err(|e| AppError::ConfigInvalid(e.to_string()))?;
        if data.url.trim().is_empty() {
            return Ok(None);
        }
        let token = match self.tokens.get() {
            Ok(t) if !t.is_empty() => t,
            _ => match &data.token_base64 {
                Some(encoded) => {
                    let decoded = BASE64
                        .decode(encoded.as_bytes())
                        .map_err(|e| AppError::ConfigInvalid(e.to_string()))?;
                    String::from_utf8(decoded)
                        .map_err(|e| AppError::ConfigInvalid(e.to_string()))?
                }
                None => return Ok(None),
            },
        };
        if token.is_empty() {
            return Ok(None);
        }
        Ok(Some(SavedConfig {
            url: data.url,
            token,
            theme: data.theme,
            language: data.language,
        }))
    }

    /// Backwards-compatible alias returning an error when no config exists.
    pub fn load(&self) -> Result<SavedConfig, AppError> {
        self.load_optional()?.ok_or(AppError::ConfigMissing)
    }

    /// Persist theme/language preferences while preserving stored credentials.
    pub fn save_preferences(&self, theme: &str, language: &str) -> Result<(), AppError> {
        let mut data = self.read_data().unwrap_or_default();
        data.theme = Some(theme.to_string());
        data.language = Some(language.to_string());
        self.write_data(&data)
    }

    /// Delete the saved credentials from both the keyring and config file.
    /// Interface preferences are kept when present; the config file is removed
    /// entirely when there is nothing left to persist.
    pub fn clear(&self) -> Result<(), AppError> {
        let _ = self.tokens.delete();
        if !self.config_path.exists() {
            return Ok(());
        }
        if let Some(mut data) = self.read_data() {
            let has_preferences = data.theme.is_some() || data.language.is_some();
            if has_preferences {
                data.url.clear();
                data.token_base64 = None;
                return self.write_data(&data);
            }
        }
        fs::remove_file(&self.config_path).map_err(|e| AppError::Io(e.to_string()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct MemoryStore {
        token: Mutex<Option<String>>,
    }

    impl MemoryStore {
        fn new() -> Self {
            Self {
                token: Mutex::new(None),
            }
        }
        fn current(&self) -> Option<String> {
            self.token.lock().unwrap().clone()
        }
    }

    impl TokenStore for MemoryStore {
        fn set(&self, token: &str) -> Result<(), AppError> {
            *self.token.lock().unwrap() = Some(token.to_string());
            Ok(())
        }
        fn get(&self) -> Result<String, AppError> {
            self.token
                .lock()
                .unwrap()
                .clone()
                .ok_or_else(|| AppError::Io("no token".into()))
        }
        fn delete(&self) -> Result<(), AppError> {
            *self.token.lock().unwrap() = None;
            Ok(())
        }
    }

    struct FailingStore;

    impl TokenStore for FailingStore {
        fn set(&self, _token: &str) -> Result<(), AppError> {
            Err(AppError::Io("keyring unavailable".into()))
        }
        fn get(&self) -> Result<String, AppError> {
            Err(AppError::Io("keyring unavailable".into()))
        }
        fn delete(&self) -> Result<(), AppError> {
            Err(AppError::Io("keyring unavailable".into()))
        }
    }

    fn temp_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gitlab_lite_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir.join("config.json")
    }

    #[test]
    fn save_and_load_uses_keyring_when_available() {
        let path = temp_path("keyring_ok");
        let store = Arc::new(MemoryStore::new());
        let mgr = ConfigManager::with_store(path.clone(), store.clone());

        mgr.save_credentials("https://gitlab.example.com", "secret-token")
            .unwrap();
        assert_eq!(store.current().as_deref(), Some("secret-token"));

        let data: ConfigData =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert!(data.token_base64.is_none());
        assert_eq!(data.url, "https://gitlab.example.com");

        let loaded = mgr.load_optional().unwrap().unwrap();
        assert_eq!(loaded.url, "https://gitlab.example.com");
        assert_eq!(loaded.token, "secret-token");

        mgr.clear().unwrap();
        assert!(store.current().is_none());
        assert!(!path.exists());
    }

    #[test]
    fn fallback_to_base64_when_keyring_unavailable() {
        let path = temp_path("keyring_fail");
        let mgr = ConfigManager::with_store(path.clone(), Arc::new(FailingStore));

        mgr.save_credentials("https://gitlab.example.com", "secret-token")
            .unwrap();
        let data: ConfigData =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(
            data.token_base64.as_deref(),
            Some(BASE64.encode("secret-token").as_str())
        );

        let loaded = mgr.load_optional().unwrap().unwrap();
        assert_eq!(loaded.token, "secret-token");

        mgr.clear().unwrap();
        assert!(!path.exists());
    }

    #[test]
    fn legacy_config_without_preferences_loads() {
        let path = temp_path("legacy");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let legacy = ConfigData {
            url: "https://legacy.example.com".into(),
            token_base64: Some(BASE64.encode("legacy-token")),
            theme: None,
            language: None,
        };
        fs::write(&path, serde_json::to_string(&legacy).unwrap()).unwrap();

        let mgr = ConfigManager::with_store(path, Arc::new(FailingStore));
        let loaded = mgr.load_optional().unwrap().unwrap();
        assert_eq!(loaded.url, "https://legacy.example.com");
        assert_eq!(loaded.token, "legacy-token");
        assert_eq!(loaded.theme, None);
        assert_eq!(loaded.language, None);
    }

    #[test]
    fn save_preferences_preserves_credentials() {
        let path = temp_path("prefs");
        let mgr = ConfigManager::with_store(path, Arc::new(FailingStore));
        mgr.save_credentials("https://gitlab.example.com", "secret-token")
            .unwrap();
        mgr.save_preferences("dark", "en").unwrap();

        let loaded = mgr.load_optional().unwrap().unwrap();
        assert_eq!(loaded.url, "https://gitlab.example.com");
        assert_eq!(loaded.token, "secret-token");
        assert_eq!(loaded.theme.as_deref(), Some("dark"));
        assert_eq!(loaded.language.as_deref(), Some("en"));
    }

    #[test]
    fn missing_config_returns_none_and_corrupt_returns_error() {
        let path = temp_path("corrupt");
        let mgr = ConfigManager::with_store(path.clone(), Arc::new(FailingStore));
        assert!(mgr.load_optional().unwrap().is_none());

        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "not json").unwrap();
        assert!(matches!(mgr.load_optional(), Err(AppError::ConfigInvalid(_))));
    }

    #[test]
    fn clear_credentials_preserves_interface_preferences() {
        let path = temp_path("clear_keeps_prefs");
        let store = Arc::new(MemoryStore::new());
        let mgr = ConfigManager::with_store(path.clone(), store.clone());
        mgr.save_credentials("https://gitlab.example.com", "secret-token")
            .unwrap();
        mgr.save_preferences("dark", "en").unwrap();

        mgr.clear().unwrap();
        assert!(store.current().is_none());
        assert!(mgr.load_optional().unwrap().is_none());

        let data: ConfigData =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert!(data.url.is_empty());
        assert!(data.token_base64.is_none());
        assert_eq!(data.theme.as_deref(), Some("dark"));
        assert_eq!(data.language.as_deref(), Some("en"));
    }

    #[test]
    fn save_preferences_creates_config_without_credentials() {
        let path = temp_path("prefs_only");
        let mgr = ConfigManager::with_store(path, Arc::new(FailingStore));
        mgr.save_preferences("dark", "zh").unwrap();
        assert!(mgr.load_optional().unwrap().is_none());
        let data: ConfigData =
            serde_json::from_str(&fs::read_to_string(mgr.config_path()).unwrap()).unwrap();
        assert_eq!(data.theme.as_deref(), Some("dark"));
        assert_eq!(data.language.as_deref(), Some("zh"));
    }
}
