use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Clone, Serialize, Deserialize)]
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

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub repositories: Vec<Repository>,
    pub endpoint: String,
    pub interval: u64,
    pub dark: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self { repositories: Vec::new(), endpoint: "127.0.0.1:30120".into(), interval: 15, dark: false }
    }
}

fn path() -> Result<PathBuf, String> {
    let base = std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config").into_os_string()))
        .ok_or("No configuration directory found")?;
    Ok(PathBuf::from(base).join("CFX-AutoPull").join("config.json"))
}

pub fn load() -> Result<Config, String> {
    match fs::read(path()?) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| e.to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
        Err(e) => Err(e.to_string()),
    }
}

pub fn save(config: &Config) -> Result<(), String> {
    let path = path()?;
    fs::create_dir_all(path.parent().ok_or("Invalid configuration path")?).map_err(|e| e.to_string())?;
    let data = serde_json::to_vec_pretty(config).map_err(|e| e.to_string())?;
    let temp = path.with_extension("tmp");
    fs::write(&temp, data).map_err(|e| e.to_string())?;
    fs::rename(temp, path).map_err(|e| e.to_string())
}
