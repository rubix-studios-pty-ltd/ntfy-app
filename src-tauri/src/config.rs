use std::fs::{create_dir_all, read_to_string, write};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::{from_str, to_string_pretty};
use tauri::{AppHandle, Manager};

const CONFIG_FILE: &str = "ntfy-config.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub instance_url: Option<String>,
}

fn config_path(app_handle: &AppHandle) -> PathBuf {
    app_handle
        .path()
        .app_config_dir()
        .expect("Failed to get app config directory")
        .join(CONFIG_FILE)
}

pub fn load_config(app_handle: &AppHandle) -> AppConfig {
    let config_path = config_path(app_handle);

    if !config_path.exists() {
        return AppConfig { instance_url: None };
    }

    match read_to_string(&config_path) {
        Ok(content) => {
            from_str::<AppConfig>(&content).unwrap_or(AppConfig { instance_url: None })
        }

        Err(_) => AppConfig { instance_url: None },
    }
}

pub fn save_config(app_handle: &AppHandle, config: &AppConfig) -> Result<(), String> {
    let config_path = config_path(app_handle);

    if let Some(parent) = config_path.parent() {
        create_dir_all(parent).map_err(|error| error.to_string())?;
    }

    let json = to_string_pretty(config).map_err(|error| error.to_string())?;

    write(&config_path, json).map_err(|error| error.to_string())
}

pub fn clear_instance(app_handle: &AppHandle) -> Result<(), String> {
    let mut config = load_config(app_handle);

    config.instance_url = None;

    save_config(app_handle, &config)
}
