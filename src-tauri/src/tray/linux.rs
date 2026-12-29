use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex};
use std::thread::{sleep, spawn};
use std::time::Duration;

use ksni::menu::{CheckmarkItem, StandardItem, Submenu};
use ksni::{Category, Handle, Icon, MenuItem, Tray, TrayMethods};
use tauri::async_runtime::{block_on, spawn as spawn_async};
use tauri::image::Image;
use tauri::{App, AppHandle, Manager, Result};

use crate::autostart::{is_autostart_enabled, toggle_autostart};
use crate::platform::is_package_managed;
use crate::tray::{check_updates, exit_app};
use crate::windows::automation::open_automation_window;
use crate::windows::hotkeys::open_hotkeys_window;
use crate::windows::logs::open_logs_window;
use crate::windows::main::{show_main_window, toggle_main_window, window_tray_label};
use crate::windows::schedule::open_schedule_window;
use crate::windows::webhook::open_webhook_window;

static TRAY_AVAILABLE: AtomicBool = AtomicBool::new(false);

static TRAY_ICONS: LazyLock<Vec<Icon>> = LazyLock::new(|| {
    [
        include_bytes!("../../../assets/ntfy-16x16.png").as_slice(),
        include_bytes!("../../../assets/ntfy-32x32.png").as_slice(),
        include_bytes!("../../../assets/ntfy-64x64.png").as_slice(),
    ]
    .into_iter()
    .map(|bytes| {
        let image = Image::from_bytes(bytes).expect("Valid tray icon PNG");

        let data = image
            .rgba()
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|rgba| [rgba[3], rgba[0], rgba[1], rgba[2]])
            .collect();

        Icon {
            width: image.width() as i32,
            height: image.height() as i32,
            data,
        }
    })
    .collect()
});

pub struct NtfyTray {
    app: AppHandle,
    label: String,
    startup_enabled: bool,
}

struct TrayHandle(Handle<NtfyTray>);

impl Tray for NtfyTray {
    fn id(&self) -> String {
        "ntfy_app".to_string()
    }

    fn title(&self) -> String {
        "ntfy".to_string()
    }

    fn icon_name(&self) -> String {
        String::new()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        TRAY_ICONS.clone()
    }

    fn category(&self) -> Category {
        Category::ApplicationStatus
    }

    fn activate(&mut self, _x: i32, _y: i32, _xdg_token: Option<String>) {
        toggle_window(&self.app);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            StandardItem {
                label: self.label.clone(),
                activate: Box::new(|tray: &mut Self, _xdg_token| {
                    toggle_window(&tray.app);
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Automation".into(),
                activate: Box::new(|tray: &mut Self, _xdg_token| {
                    dispatch(&tray.app, |app| {
                        open_automation_window(app);
                    });
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Webhook".into(),
                activate: Box::new(|tray: &mut Self, _xdg_token| {
                    dispatch(&tray.app, |app| {
                        open_webhook_window(app);
                    });
                }),
                ..Default::default()
            }
            .into(),
            Submenu {
                label: "Settings".into(),
                submenu: vec![
                    CheckmarkItem {
                        label: "Startup".into(),
                        checked: self.startup_enabled,
                        activate: Box::new(|tray: &mut Self, _xdg_token| {
                            toggle_startup(&tray.app);
                        }),
                        ..Default::default()
                    }
                    .into(),
                    StandardItem {
                        label: "Schedule".into(),
                        activate: Box::new(|tray: &mut Self, _xdg_token| {
                            dispatch(&tray.app, |app| {
                                open_schedule_window(app);
                            });
                        }),
                        ..Default::default()
                    }
                    .into(),
                    StandardItem {
                        label: "Hotkeys".into(),
                        activate: Box::new(|tray: &mut Self, _xdg_token| {
                            dispatch(&tray.app, |app| {
                                open_hotkeys_window(app);
                            });
                        }),
                        ..Default::default()
                    }
                    .into(),
                    StandardItem {
                        label: "Logs".into(),
                        activate: Box::new(|tray: &mut Self, _xdg_token| {
                            dispatch(&tray.app, |app| {
                                open_logs_window(app);
                            });
                        }),
                        ..Default::default()
                    }
                    .into(),
                ],
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Update".into(),
                enabled: !is_package_managed(),
                activate: Box::new(|tray: &mut Self, _xdg_token| {
                    dispatch(&tray.app, |app| {
                        check_updates(app);
                    });
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Exit".into(),
                activate: Box::new(|tray: &mut Self, _xdg_token| {
                    let app = tray.app.clone();

                    spawn(move || {
                        exit_app(&app);
                    });
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

pub fn setup_tray(app: &App) -> Result<()> {
    let tray = NtfyTray {
        app: app.handle().clone(),
        label: window_tray_label(app.handle()).into(),
        startup_enabled: is_autostart_enabled(app.handle()),
    };

    match block_on(
        tray.disable_dbus_name(true)
            .assume_sni_available(true)
            .spawn(),
    ) {
        Ok(handle) => {
            app.manage(TrayHandle(handle));

            monitor_tray(app.handle());
        }
        Err(error) => {
            set_tray_available(app.handle(), false);

            eprintln!("Failed to spawn Linux ksni tray: {error}");
        }
    }

    Ok(())
}

pub fn tray_available(app: &AppHandle) -> bool {
    TRAY_AVAILABLE.load(Ordering::Acquire) && app.try_state::<TrayHandle>().is_some()
}

pub fn sync_tray_label(app: &AppHandle) {
    dispatch(app, |app| {
        let label: String = window_tray_label(app).into();

        update_tray(app, move |tray| {
            tray.label = label;
        });
    });
}

fn set_tray_available(app: &AppHandle, available: bool) {
    let previous = TRAY_AVAILABLE.swap(available, Ordering::AcqRel);

    if available {
        if !previous {
            sync_tray_label(app);
        }

        return;
    }

    dispatch(app, |app| {
        if !tray_available(app)
            && app
                .get_webview_window("main")
                .is_some_and(|window| !window.is_visible().unwrap_or(true))
        {
            show_main_window(app);
        }
    });
}

fn monitor_tray(app: &AppHandle) {
    let app = app.clone();

    spawn(move || {
        loop {
            let Some(state) = app.try_state::<TrayHandle>() else {
                set_tray_available(&app, false);

                break;
            };

            let handle = state.0.clone();

            if block_on(handle.update(|_| ())).is_none() {
                set_tray_available(&app, false);

                break;
            }

            if watcher_available() {
                set_tray_available(&app, true);

                break;
            }

            set_tray_available(&app, false);

            sleep(Duration::from_secs(2));
        }
    });
}

fn watcher_available() -> bool {
    Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--timeout",
            "2",
            "--dest",
            "org.kde.StatusNotifierWatcher",
            "--object-path",
            "/StatusNotifierWatcher",
            "--method",
            "org.freedesktop.DBus.Properties.Get",
            "org.kde.StatusNotifierWatcher",
            "IsStatusNotifierHostRegistered",
        ])
        .output()
        .is_ok_and(|output| {
            output.status.success() && String::from_utf8_lossy(&output.stdout).trim() == "(<true>,)"
        })
}

fn toggle_window(app: &AppHandle) {
    dispatch(app, |app| {
        let label = toggle_main_window(app);

        update_tray(app, move |tray| {
            tray.label = label.into();
        });
    });
}

fn toggle_startup(app: &AppHandle) {
    let app = app.clone();

    spawn(move || {
        static LOCK: Mutex<()> = Mutex::new(());

        let Ok(_guard) = LOCK.lock() else {
            return;
        };

        if let Err(error) = toggle_autostart(&app) {
            eprintln!("Failed to toggle autostart: {error}");
        }

        let enabled = is_autostart_enabled(&app);

        update_tray(&app, move |tray| {
            tray.startup_enabled = enabled;
        });
    });
}

fn update_tray<F>(app: &AppHandle, update: F)
where
    F: FnOnce(&mut NtfyTray) + Send + 'static,
{
    let Some(state) = app.try_state::<TrayHandle>() else {
        return;
    };

    let handle = state.0.clone();
    let app = app.clone();

    spawn_async(async move {
        if handle.update(update).await.is_none() {
            set_tray_available(&app, false);
        }
    });
}

fn dispatch<F>(app: &AppHandle, action: F)
where
    F: FnOnce(&AppHandle) + Send + 'static,
{
    let app_handle = app.clone();

    if let Err(error) = app.run_on_main_thread(move || {
        action(&app_handle);
    }) {
        eprintln!("Failed to dispatch tray action: {error}");
    }
}
