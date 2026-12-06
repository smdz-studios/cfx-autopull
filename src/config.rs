use serde::{Deserialize, Serialize};
use crate::i18n::Language;
use std::{fs, path::PathBuf};

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Repository {
    pub path: String,
    pub branch: String,
    pub resource: String,
    pub enabled: bool,
    pub deploy: bool,
}

impl Default for Repository {
    fn default() -> Self {
        Self { path: String::new(), branch: "main".into(), resource: String::new(), enabled: true, deploy: false }
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub repositories: Vec<Repository>,
    pub endpoint: String,
    pub interval: u64,
    pub dark: bool,
    pub show_tooltips: bool,
    pub check_updates: bool,
    pub language: Language,
    pub automatic: bool,
    pub start_with_windows: bool,
    pub start_minimized: bool,
    pub credential: Option<StoredCredential>,
    pub window_size: Option<[i32; 2]>,
    pub window_position: Option<[i32; 2]>,
    pub window_maximized: bool,
    pub quiet_logs: bool,
    pub tutorial_seen: bool,
    pub confirm_exit: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self { repositories: Vec::new(), endpoint: "127.0.0.1:30120".into(), interval: 15, dark: false, show_tooltips: true, check_updates: true, language: Language::default(), automatic: false, start_with_windows: false, start_minimized: false, credential: None, window_size: None, window_position: None, window_maximized: false, quiet_logs: true, tutorial_seen: false, confirm_exit: true }
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredCredential {
    pub endpoint: String,
    pub encrypted: Vec<u8>,
}

fn default_path() -> Result<PathBuf, String> {
    let base = std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config").into_os_string()))
        .ok_or("No configuration directory found")?;
    Ok(PathBuf::from(base).join("CFX-AutoPull").join("config.json"))
}

fn locator() -> Result<PathBuf, String> {
    Ok(default_path()?.with_file_name("config-location.json"))
}

pub fn path() -> Result<PathBuf, String> {
    match fs::read(locator()?) {
        Ok(bytes) => {
            let folder: PathBuf = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            if !folder.is_absolute() { return Err("Invalid configuration folder".into()); }
            Ok(folder.join("config.json"))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => default_path(),
        Err(e) => Err(e.to_string()),
    }
}

pub fn relocate(folder: &std::path::Path, config: &Config) -> Result<(), String> {
    if !folder.is_absolute() { return Err("Invalid configuration folder".into()); }
    let destination = folder.join("config.json");
    let current = path()?;
    if destination == current || (destination.exists() && fs::canonicalize(&destination).ok() == fs::canonicalize(&current).ok() && current.exists()) {
        return Ok(());
    }
    if destination.exists() {
        let existing: Config = serde_json::from_slice(&fs::read(&destination).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        if existing != *config { return Err("Configuration already exists in selected folder".into()); }
    } else {
        save_to(&destination, config)?;
    }
    let marker = serde_json::to_vec(folder).map_err(|e| e.to_string())?;
    write_atomic(&locator()?, &marker)
}

pub fn load() -> Result<Config, String> {
    let selected = path()?;
    match fs::read(&selected) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| e.to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && selected == default_path()? => Ok(Config::default()),
        Err(e) => Err(e.to_string()),
    }
}

pub fn save(config: &Config) -> Result<(), String> {
    save_to(&path()?, config)
}

fn save_to(path: &std::path::Path, config: &Config) -> Result<(), String> {
    let data = serde_json::to_vec_pretty(config).map_err(|e| e.to_string())?;
    write_atomic(path, &data)
}

fn write_atomic(path: &std::path::Path, data: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let parent = path.parent().ok_or("Invalid configuration path")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    temp.write_all(data).map_err(|e| e.to_string())?;
    temp.as_file().sync_all().map_err(|e| e.to_string())?;
    temp.persist(path).map_err(|e| e.error.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_config_migrates_with_safe_defaults() {
        let old = r#"{"endpoint":"127.0.0.1:30120","interval":30,"dark":true,"repositories":[{"path":"C:/test","branch":"main","resource":"example_resource","enabled":true,"deploy":false}]}"#;
        let config: Config = serde_json::from_str(old).unwrap();
        assert_eq!(config.interval, 30);
        assert!(config.dark);
        assert!(config.show_tooltips);
        assert!(config.check_updates);
        assert!(config.language == Language::En);
        assert!(!config.automatic);
        assert!(!config.start_with_windows);
        assert!(!config.start_minimized);
        assert!(config.confirm_exit);
        assert!(config.credential.is_none());
        assert_eq!(config.repositories.len(), 1);
    }

    #[test]
    fn saved_configuration_can_be_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        let mut config = Config::default();
        save_to(&path, &config).unwrap();
        config.language = Language::Es;
        config.interval = 42;
        config.show_tooltips = false;
        config.tutorial_seen = true;
        config.confirm_exit = false;
        config.check_updates = false;
        config.start_with_windows = true;
        config.start_minimized = true;
        save_to(&path, &config).unwrap();
        let loaded: Config = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert!(loaded == config);
        assert!(!loaded.show_tooltips);
        assert!(loaded.tutorial_seen);
        assert!(!loaded.confirm_exit);
        assert!(!loaded.check_updates);
        assert!(!path.with_extension("tmp").exists());
    }

    #[test]
    fn configuration_round_trip() {
        let config = Config {
            automatic: true,
            language: Language::Es,
            credential: Some(StoredCredential { endpoint: "127.0.0.1:30120".into(), encrypted: vec![1, 2, 3] }),
            ..Config::default()
        };
        let decoded: Config = serde_json::from_slice(&serde_json::to_vec(&config).unwrap()).unwrap();
        assert!(decoded == config);
    }
}
