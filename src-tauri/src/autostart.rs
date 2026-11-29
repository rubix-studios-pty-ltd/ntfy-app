use std::io;
use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

pub fn is_autostart_enabled(app: &AppHandle) -> bool {
    #[cfg(target_os = "linux")]
    if crate::platform::is_flatpak() {
        return flatpak::is_enabled(app);
    }

    app.autolaunch().is_enabled().unwrap_or(false)
}

pub fn enable_autostart(app: &AppHandle) -> io::Result<()> {
    #[cfg(target_os = "linux")]
    if crate::platform::is_flatpak() {
        return flatpak::set_enabled(app, true);
    }

    app.autolaunch()
        .enable()
        .map_err(|error| io::Error::other(error.to_string()))
}

pub fn disable_autostart(app: &AppHandle) -> io::Result<()> {
    #[cfg(target_os = "linux")]
    if crate::platform::is_flatpak() {
        return flatpak::set_enabled(app, false);
    }

    app.autolaunch()
        .disable()
        .map_err(|error| io::Error::other(error.to_string()))
}

pub fn toggle_autostart(app: &AppHandle) -> io::Result<bool> {
    if is_autostart_enabled(app) {
        disable_autostart(app)?;
        Ok(false)
    } else {
        enable_autostart(app)?;
        Ok(true)
    }
}

#[cfg(target_os = "linux")]
mod flatpak {
    use ashpd::desktop::background::Background;
    use std::fs;
    use std::io;
    use std::path::PathBuf;
    use tauri::{AppHandle, Manager};

    fn state_path(app: &AppHandle) -> io::Result<PathBuf> {
        app.path()
            .app_config_dir()
            .map(|path| path.join("autostart.state"))
            .map_err(io::Error::other)
    }

    pub fn is_enabled(app: &AppHandle) -> bool {
        state_path(app)
            .and_then(fs::read_to_string)
            .is_ok_and(|value| value.trim() == "true")
    }

    pub fn set_enabled(app: &AppHandle, enabled: bool) -> io::Result<()> {
        let actual = tauri::async_runtime::block_on(async {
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

        let path = state_path(app)?;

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
}
