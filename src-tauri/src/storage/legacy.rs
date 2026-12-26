use std::fs::{read_to_string, remove_file};

use rusqlite::{Connection, params};
use serde_json::{Value, from_str};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::db::{DbState, repo::ntfy as repository};
use crate::ntfy::http::validate_server;

pub fn import_settings(app: &AppHandle, connection: &Connection) -> Result<(), String> {
    let path = app
        .path()
        .app_config_dir()
        .map_err(|error| error.to_string())?
        .join("ntfy-config.json");

    if !path.exists() {
        return Ok(());
    }

    let content = read_to_string(&path).map_err(|error| error.to_string())?;

    let config: Value = from_str(&content).map_err(|error| error.to_string())?;

    if let Some(url) = config.get("instance_url").and_then(Value::as_str)
        && let Ok(url) = validate_server(url)
    {
        connection
            .execute(
                "
                INSERT OR IGNORE INTO ntfy_servers (
                    id, name, url, auth_kind, username, secret, enabled
                ) VALUES (
                    'legacy', 'Previous server', ?1, 'none', '', '', 0
                )
                ",
                params![url],
            )
            .map_err(|error| error.to_string())?;
    }

    remove_file(path).map_err(|error| error.to_string())
}

pub fn clear_browser_profile(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<DbState>();

    let connection = state
        .conn
        .lock()
        .map_err(|_| "Database lock poisoned".to_string())?;

    if repository::meta(&connection, "legacy_browser_cleared")?.is_some() {
        return Ok(());
    }

    let window = WebviewWindowBuilder::new(app, "legacy-cleanup", WebviewUrl::App("/".into()))
        .visible(false)
        .incognito(false)
        .build()
        .map_err(|_| "Cannot open the legacy browser profile for cleanup".to_string())?;

    let result = window.clear_all_browsing_data();

    let _ = window.destroy();

    result
        .map_err(|_| "Cannot clear the legacy web session. Restart Ntfy to retry.".to_string())?;

    connection
        .execute(
            "
            INSERT INTO app_meta (key, value)
            VALUES ('legacy_browser_cleared', '1')
            ",
            [],
        )
        .map_err(|error| error.to_string())?;

    Ok(())
}
