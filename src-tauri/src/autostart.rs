use std::io::{Error, Result};

#[cfg(any(target_os = "linux", target_os = "windows"))]
use std::io::ErrorKind;

#[cfg(target_os = "linux")]
use std::fs::{create_dir_all, read_to_string, write};

#[cfg(target_os = "linux")]
use std::path::PathBuf;

#[cfg(target_os = "linux")]
use ashpd::desktop::background::Background;

use tauri::AppHandle;

#[cfg(target_os = "linux")]
use tauri::{Manager, async_runtime::block_on};

use tauri_plugin_autostart::ManagerExt;

#[cfg(target_os = "windows")]
use windows::ApplicationModel::{StartupTask, StartupTaskState};

#[cfg(target_os = "windows")]
use windows::core::{HSTRING, init_mta};

#[cfg(target_os = "linux")]
use crate::platform::is_flatpak;

#[cfg(target_os = "windows")]
use crate::platform::is_msix;

#[cfg(target_os = "windows")]
const TASK_ID: &str = "NtfyStartup";

pub fn is_autostart_enabled(app: &AppHandle) -> bool {
    #[cfg(target_os = "windows")]
    if is_msix() {
        return msix_is_enabled().unwrap_or_else(|error| {
            eprintln!("Failed to retrieve startup state: {error}");

            false
        });
    }

    #[cfg(target_os = "linux")]
    if is_flatpak() {
        return flatpak_is_enabled(app);
    }

    app.autolaunch().is_enabled().unwrap_or(false)
}

pub fn enable_autostart(app: &AppHandle) -> Result<()> {
    #[cfg(target_os = "windows")]
    if is_msix() {
        return msix_set_enabled(true);
    }

    #[cfg(target_os = "linux")]
    if is_flatpak() {
        return flatpak_set_enabled(app, true);
    }

    app.autolaunch()
        .enable()
        .map_err(|error| Error::other(error.to_string()))
}

pub fn disable_autostart(app: &AppHandle) -> Result<()> {
    #[cfg(target_os = "windows")]
    if is_msix() {
        return msix_set_enabled(false);
    }

    #[cfg(target_os = "linux")]
    if is_flatpak() {
        return flatpak_set_enabled(app, false);
    }

    app.autolaunch()
        .disable()
        .map_err(|error| Error::other(error.to_string()))
}

pub fn toggle_autostart(app: &AppHandle) -> Result<bool> {
    #[cfg(target_os = "windows")]
    if is_msix() {
        let enabled = !msix_is_enabled()?;

        msix_set_enabled(enabled)?;

        return msix_is_enabled();
    }

    if is_autostart_enabled(app) {
        disable_autostart(app)?;

        Ok(false)
    } else {
        enable_autostart(app)?;

        Ok(true)
    }
}

#[cfg(target_os = "windows")]
fn msix_task() -> Result<StartupTask> {
    init_mta().map_err(Error::other)?;

    StartupTask::GetAsync(&HSTRING::from(TASK_ID))
        .map_err(Error::other)?
        .join()
        .map_err(Error::other)
}

#[cfg(target_os = "windows")]
fn msix_state_enabled(state: StartupTaskState) -> bool {
    matches!(
        state,
        StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy
    )
}

#[cfg(target_os = "windows")]
fn msix_is_enabled() -> Result<bool> {
    let state = msix_task()?.State().map_err(Error::other)?;

    Ok(msix_state_enabled(state))
}

#[cfg(target_os = "windows")]
fn msix_set_enabled(enabled: bool) -> Result<()> {
    let task = msix_task()?;
    let state = task.State().map_err(Error::other)?;

    if msix_state_enabled(state) == enabled {
        return Ok(());
    }

    if enabled {
        if state == StartupTaskState::DisabledByUser {
            return Err(Error::new(
                ErrorKind::PermissionDenied,
                "Startup must be enabled through Windows Settings",
            ));
        }

        if state == StartupTaskState::DisabledByPolicy {
            return Err(Error::new(
                ErrorKind::PermissionDenied,
                "Startup is disabled by Windows policy",
            ));
        }

        let state = task
            .RequestEnableAsync()
            .map_err(Error::other)?
            .join()
            .map_err(Error::other)?;

        if !msix_state_enabled(state) {
            return Err(Error::new(
                ErrorKind::PermissionDenied,
                "Windows did not enable startup",
            ));
        }
    } else {
        if state == StartupTaskState::EnabledByPolicy {
            return Err(Error::new(
                ErrorKind::PermissionDenied,
                "Startup is enforced by Windows policy",
            ));
        }

        task.Disable().map_err(Error::other)?;

        let state = task.State().map_err(Error::other)?;

        if msix_state_enabled(state) {
            return Err(Error::new(
                ErrorKind::PermissionDenied,
                "Windows did not disable startup",
            ));
        }
    }

    Ok(())
}

#[cfg(target_os = "linux")]
fn flatpak_state_path(app: &AppHandle) -> Result<PathBuf> {
    app.path()
        .app_config_dir()
        .map(|path| path.join("autostart.state"))
        .map_err(Error::other)
}

#[cfg(target_os = "linux")]
fn flatpak_is_enabled(app: &AppHandle) -> bool {
    flatpak_state_path(app)
        .and_then(read_to_string)
        .is_ok_and(|value| value.trim() == "true")
}

#[cfg(target_os = "linux")]
fn flatpak_set_enabled(app: &AppHandle, enabled: bool) -> Result<()> {
    let actual = block_on(async {
        let response = Background::request()
            .reason("Receive Ntfy notifications in the background")
            .auto_start(enabled)
            .dbus_activatable(false)
            .send()
            .await
            .map_err(Error::other)?
            .response()
            .map_err(Error::other)?;

        Ok::<bool, Error>(response.auto_start())
    })?;

    let path = flatpak_state_path(app)?;

    if let Some(parent) = path.parent() {
        create_dir_all(parent)?;
    }

    write(path, actual.to_string())?;

    if actual != enabled {
        return Err(Error::new(
            ErrorKind::PermissionDenied,
            "Autostart request was not granted",
        ));
    }

    Ok(())
}
