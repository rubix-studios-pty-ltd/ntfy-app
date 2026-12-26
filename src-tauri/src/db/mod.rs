use std::fs::{create_dir_all, remove_file};
use std::sync::{Arc, Mutex};

#[cfg(unix)]
use std::fs::{Permissions, set_permissions};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use rusqlite::Connection;
use tauri::async_runtime::spawn_blocking;
use tauri::{AppHandle, Manager, State};

use crate::storage;

pub(crate) mod migrations;
pub mod models;
pub mod repo;

#[derive(Clone)]
pub struct DbState {
    pub conn: Arc<Mutex<Connection>>,
}

pub fn init(app: &AppHandle) -> Result<DbState, String> {
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?;

    create_dir_all(&directory).map_err(|error| error.to_string())?;

    #[cfg(unix)]
    set_permissions(&directory, Permissions::from_mode(0o700))
        .map_err(|error| error.to_string())?;

    let path = directory.join("ntfy.sqlite");
    let pending = directory.join("ntfy.encrypted-pending.sqlite");
    let legacy = directory.join("automation.sqlite");

    let key = storage::key::database_key(path.exists() || pending.exists())?;

    if !path.exists() && legacy.exists() {
        storage::encryption::migrate_plaintext(&legacy, &pending, &path, &key)?;
    }

    let connection = storage::encryption::open(&path, &key)?;

    storage::encryption::configure_runtime(&connection)?;

    migrations::run(&connection).map_err(|error| error.to_string())?;

    storage::legacy::import_settings(app, &connection)?;

    let migrated: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM app_meta WHERE key='legacy_database_imported')",
            [],
            |row| row.get(0),
        )
        .map_err(|error| error.to_string())?;

    if migrated {
        for name in [
            "automation.sqlite",
            "automation.sqlite-wal",
            "automation.sqlite-shm",
            "automation.sqlite-journal",
        ] {
            let file = directory.join(name);

            if file.exists() {
                remove_file(file).map_err(|error| error.to_string())?;
            }
        }
    }

    repo::ntfy::cleanup(&connection)?;

    Ok(DbState {
        conn: Arc::new(Mutex::new(connection)),
    })
}

pub async fn run<T, F>(state: State<'_, DbState>, f: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(&Connection) -> Result<T, String> + Send + 'static,
{
    let connection = state.conn.clone();

    spawn_blocking(move || {
        let guard = connection
            .lock()
            .map_err(|_| "Database lock poisoned".to_string())?;

        f(&guard)
    })
    .await
    .map_err(|error| error.to_string())?
}
