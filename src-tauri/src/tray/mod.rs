pub mod system;

use tauri::AppHandle;
use tauri::async_runtime::spawn;
use tauri_plugin_updater::UpdaterExt;
use tauri_plugin_window_state::{AppHandleExt, StateFlags};

#[cfg(target_os = "windows")]
use tauri_plugin_opener::OpenerExt;

use crate::platform::is_package_managed;

#[cfg(target_os = "windows")]
use crate::platform::is_msix;

#[cfg(target_os = "windows")]
const STORE_URL: &str = "ms-windows-store://pdp/?ProductId=9NVX3M9XCC39";

pub fn check_updates(handle: &AppHandle) {
    #[cfg(target_os = "windows")]
    if is_msix() {
        if let Err(error) = handle.opener().open_url(STORE_URL, None::<&str>) {
            eprintln!("Failed to open Microsoft Store: {error}");
        }

        return;
    }

    if is_package_managed() {
        return;
    }

    let handle = handle.clone();

    spawn(async move {
        let updater = match handle.updater() {
            Ok(updater) => updater,
            Err(error) => {
                eprintln!("Failed to initialize updater: {error}");

                return;
            }
        };

        match updater.check().await {
            Ok(Some(update)) => {
                println!("Update available: {}", update.version);

                if let Err(error) = update
                    .download_and_install(|_chunk_length, _content_length| {}, || {})
                    .await
                {
                    eprintln!("Failed to install update: {error}");

                    return;
                }

                handle.restart();
            }
            Ok(None) => {
                println!("No updates available");
            }
            Err(error) => {
                eprintln!("Failed to check for updates: {error}");
            }
        }
    });
}

pub fn exit_app(app: &AppHandle) {
    let _ = app.save_window_state(StateFlags::SIZE | StateFlags::POSITION);

    app.exit(0);
}
