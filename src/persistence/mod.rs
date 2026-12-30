pub mod cache;
pub mod config;

use std::fs;
use std::path::{Path, PathBuf};

pub const APP_DIR_NAME: &str = "GitLabLite";
pub const LEGACY_DIR_NAME: &str = "tes";

/// Base directory for GitLabLite configuration and cache files.
///
/// `GITLABLITE_DATA_DIR` overrides the platform default, which is useful for
/// portable installs and for isolated test runs.
pub fn data_dir() -> PathBuf {
    if let Some(dir) = data_dir_override() {
        return dir;
    }
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(APP_DIR_NAME)
}

fn data_dir_override() -> Option<PathBuf> {
    let dir = std::env::var("GITLABLITE_DATA_DIR").ok()?;
    let dir = dir.trim();
    if dir.is_empty() {
        None
    } else {
        Some(PathBuf::from(dir))
    }
}

/// Legacy base directory used by earlier versions.
pub fn legacy_data_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(LEGACY_DIR_NAME)
}

/// Copy a file from the legacy directory to the new directory if the new
/// file does not exist yet and the legacy file does. The legacy file is kept.
pub fn migrate_file_if_needed(file_name: &str, new_dir: &Path, legacy_dir: &Path) -> bool {
    // An explicit data directory is meant to be self-contained; don't pull
    // files in from the platform-default legacy location.
    if data_dir_override().is_some() {
        return false;
    }
    let new_path = new_dir.join(file_name);
    let legacy_path = legacy_dir.join(file_name);
    if new_path.exists() || !legacy_path.exists() {
        return false;
    }
    if fs::create_dir_all(new_dir).is_err() {
        return false;
    }
    fs::copy(&legacy_path, &new_path).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migration_copies_legacy_file_without_deleting_it() {
        let base = std::env::temp_dir().join(format!(
            "gitlab_lite_migrate_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        let new_dir = base.join("GitLabLite");
        let legacy_dir = base.join("tes");
        fs::create_dir_all(&legacy_dir).unwrap();
        fs::write(legacy_dir.join("config.json"), "{\"url\":\"x\"}").unwrap();

        assert!(migrate_file_if_needed("config.json", &new_dir, &legacy_dir));
        assert_eq!(
            fs::read_to_string(new_dir.join("config.json")).unwrap(),
            "{\"url\":\"x\"}"
        );
        assert!(legacy_dir.join("config.json").exists());

        // Second run does not overwrite existing new file.
        fs::write(new_dir.join("config.json"), "{\"url\":\"y\"}").unwrap();
        assert!(!migrate_file_if_needed("config.json", &new_dir, &legacy_dir));
        assert_eq!(
            fs::read_to_string(new_dir.join("config.json")).unwrap(),
            "{\"url\":\"y\"}"
        );
        let _ = fs::remove_dir_all(&base);
    }
}
