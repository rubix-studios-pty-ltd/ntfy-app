use std::io;

use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

#[cfg(target_os = "linux")]
use std::{fs, path::PathBuf};

#[cfg(target_os = "linux")]
use ashpd::desktop::background::Background;

#[cfg(target_os = "linux")]
use tauri::{Manager, async_runtime};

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

pub fn enable_autostart(app: &AppHandle) -> io::Result<()> {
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
        .map_err(|error| io::Error::other(error.to_string()))
}

pub fn disable_autostart(app: &AppHandle) -> io::Result<()> {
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
        .map_err(|error| io::Error::other(error.to_string()))
}

pub fn toggle_autostart(app: &AppHandle) -> io::Result<bool> {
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
fn msix_task() -> io::Result<StartupTask> {
    init_mta().map_err(io::Error::other)?;

    StartupTask::GetAsync(&HSTRING::from(TASK_ID))
        .map_err(io::Error::other)?
        .join()
        .map_err(io::Error::other)
}

#[cfg(target_os = "windows")]
fn msix_state_enabled(state: StartupTaskState) -> bool {
    matches!(
        state,
        StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy
    )
}

#[cfg(target_os = "windows")]
fn msix_is_enabled() -> io::Result<bool> {
    let state = msix_task()?.State().map_err(io::Error::other)?;

    Ok(msix_state_enabled(state))
}

#[cfg(target_os = "windows")]
fn msix_set_enabled(enabled: bool) -> io::Result<()> {
    let task = msix_task()?;
    let state = task.State().map_err(io::Error::other)?;

    if msix_state_enabled(state) == enabled {
        return Ok(());
    }

    if enabled {
        if state == StartupTaskState::DisabledByUser {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Startup must be enabled through Windows Settings",
            ));
        }

        if state == StartupTaskState::DisabledByPolicy {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Startup is disabled by Windows policy",
            ));
        }

        let state = task
            .RequestEnableAsync()
            .map_err(io::Error::other)?
            .join()
            .map_err(io::Error::other)?;

        if !msix_state_enabled(state) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Windows did not enable startup",
            ));
        }
    } else {
        if state == StartupTaskState::EnabledByPolicy {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Startup is enforced by Windows policy",
            ));
        }

        task.Disable().map_err(io::Error::other)?;

        let state = task.State().map_err(io::Error::other)?;

        if msix_state_enabled(state) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Windows did not disable startup",
            ));
        }
    }

    Ok(())
}

#[cfg(target_os = "linux")]
fn flatpak_state_path(app: &AppHandle) -> io::Result<PathBuf> {
    app.path()
        .app_config_dir()
        .map(|path| path.join("autostart.state"))
        .map_err(io::Error::other)
}

#[cfg(target_os = "linux")]
fn flatpak_is_enabled(app: &AppHandle) -> bool {
    flatpak_state_path(app)
        .and_then(fs::read_to_string)
        .is_ok_and(|value| value.trim() == "true")
}

#[cfg(target_os = "linux")]
fn flatpak_set_enabled(app: &AppHandle, enabled: bool) -> io::Result<()> {
    let actual = async_runtime::block_on(async {
        let response = Background::request()
            .reason("Receive Ntfy notifications in the background")
            .auto_start(enabled)
            .dbus_activatable(false)
            .send()
            .await
            .map_err(io::Error::other)?
            .response()
            .map_err(io::Error::other)?;

        Ok::<bool, io::Error>(response.auto_start())
    })?;

    let path = flatpak_state_path(app)?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, actual.to_string())?;

    if actual != enabled {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Autostart request was not granted",
        ));
    }

    Ok(())
}
