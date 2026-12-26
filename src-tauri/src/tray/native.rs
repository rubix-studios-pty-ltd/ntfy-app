use std::thread::spawn;

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Manager, Result, Wry};

use crate::autostart::{is_autostart_enabled, toggle_autostart};
use crate::platform::is_msix;
use crate::tray::{check_updates, exit_app};
use crate::windows::automation::open_automation_window;
use crate::windows::hotkeys::open_hotkeys_window;
use crate::windows::logs::open_logs_window;
use crate::windows::main::{toggle_main_window, window_tray_label};
use crate::windows::schedule::open_schedule_window;
use crate::windows::webhook::open_webhook_window;

pub struct TrayMenuState {
    open_item: MenuItem<Wry>,
}

pub fn sync_tray_label(app: &AppHandle) {
    let label = window_tray_label(app);

    if let Some(state) = app.try_state::<TrayMenuState>() {
        let _ = state.open_item.set_text(label);
    }
}

pub fn setup_tray(app: &App) -> Result<()> {
    let window_status = window_tray_label(app.handle());
    let open = MenuItem::with_id(app, "open", window_status, true, None::<&str>)?;

    app.manage(TrayMenuState {
        open_item: open.clone(),
    });

    let automation = MenuItem::with_id(app, "automation", "Automation", true, None::<&str>)?;
    let webhook = MenuItem::with_id(app, "webhook", "Webhook", true, None::<&str>)?;
    let logs = MenuItem::with_id(app, "logs", "Logs", true, None::<&str>)?;

    let packaged = is_msix();
    let autostart_enabled = !packaged && is_autostart_enabled(app.handle());

    let autostart = CheckMenuItem::with_id(
        app,
        "autostart",
        "Startup",
        !packaged,
        autostart_enabled,
        None::<&str>,
    )?;

    let startup_item = autostart.clone();

    let schedule = MenuItem::with_id(app, "schedule", "Schedule", true, None::<&str>)?;
    let hotkeys = MenuItem::with_id(app, "hotkeys", "Hotkeys", true, None::<&str>)?;

    let updates = MenuItem::with_id(app, "check_updates", "Update", true, None::<&str>)?;
    let exit = MenuItem::with_id(app, "exit", "Exit", true, None::<&str>)?;

    let separator = PredefinedMenuItem::separator(app)?;

    let tools_menu =
        Submenu::with_id_and_items(app, "tools", "Tools", true, &[&automation, &webhook])?;

    let settings_menu = Submenu::with_id_and_items(
        app,
        "settings",
        "Settings",
        true,
        &[&autostart, &schedule, &hotkeys, &logs],
    )?;

    let menu = Menu::with_items(
        app,
        &[
            &open,
            &separator,
            &tools_menu,
            &settings_menu,
            &separator,
            &updates,
            &exit,
        ],
    )?;

    let Some(icon) = app.default_window_icon().cloned() else {
        return Ok(());
    };

    let _tray = TrayIconBuilder::new()
        .icon(icon)
        .tooltip("Ntfy")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id.as_ref() {
            "open" => {
                toggle_main_window(app);
                sync_tray_label(app);
            }

            "automation" => {
                open_automation_window(app);
            }

            "webhook" => {
                open_webhook_window(app);
            }

            "autostart" => {
                if packaged {
                    sync_startup(app, &startup_item, true);
                } else {
                    if let Err(error) = toggle_autostart(app) {
                        eprintln!("Failed to toggle autostart: {error}");
                    }

                    let enabled = is_autostart_enabled(app);

                    let _ = startup_item.set_checked(enabled);
                }
            }

            "hotkeys" => {
                open_hotkeys_window(app);
            }

            "schedule" => {
                open_schedule_window(app);
            }

            "logs" => {
                open_logs_window(app);
            }

            "check_updates" => {
                check_updates(app);
            }

            "exit" => {
                exit_app(app);
            }

            _ => {}
        })
        .on_tray_icon_event(move |tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();

                toggle_main_window(app);
                sync_tray_label(app);
            }
        })
        .build(app)?;

    if packaged {
        sync_startup(app.handle(), &autostart, false);
    }

    Ok(())
}

fn sync_startup(app: &AppHandle, item: &CheckMenuItem<Wry>, toggle: bool) {
    let _ = item.set_enabled(false);

    let app = app.clone();
    let item = item.clone();

    spawn(move || {
        if toggle && let Err(error) = toggle_autostart(&app) {
            eprintln!("Failed to toggle autostart: {error}");
        }

        let enabled = is_autostart_enabled(&app);

        if let Err(error) = app.run_on_main_thread(move || {
            let _ = item.set_checked(enabled);
            let _ = item.set_enabled(true);
        }) {
            eprintln!("Failed to synchronise startup menu: {error}");
        }
    });
}
