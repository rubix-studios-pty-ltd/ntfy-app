use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::autostart::{is_autostart_enabled, toggle_autostart};
use crate::platform::is_package_managed;
use crate::tray::{check_updates, exit_app};
use crate::windows::automation::open_automation_window;
use crate::windows::hotkeys::open_hotkeys_window;
use crate::windows::logs::open_logs_window;
use crate::windows::main::{toggle_main_window, window_tray_label};
use crate::windows::schedule::open_schedule_window;
use crate::windows::webhook::open_webhook_window;

#[cfg(target_os = "windows")]
use crate::platform::is_msix;

pub struct TrayMenuState {
    open_item: MenuItem<Wry>,
}

pub fn sync_tray_label(app: &AppHandle) {
    let label = window_tray_label(app);

    if let Some(state) = app.try_state::<TrayMenuState>() {
        let _ = state.open_item.set_text(label);
    }
}

pub fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let window_status = window_tray_label(app.handle());
    let open = MenuItem::with_id(app, "open", window_status, true, None::<&str>)?;

    app.manage(TrayMenuState {
        open_item: open.clone(),
    });

    let automation = MenuItem::with_id(app, "automation", "Automation", true, None::<&str>)?;
    let webhook = MenuItem::with_id(app, "webhook", "Webhook", true, None::<&str>)?;
    let logs = MenuItem::with_id(app, "logs", "Logs", true, None::<&str>)?;

    let autostart_enabled = is_autostart_enabled(app.handle());
    let autostart = CheckMenuItem::with_id(
        app,
        "autostart",
        "Startup",
        true,
        autostart_enabled,
        None::<&str>,
    )?;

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
                if let Err(error) = toggle_autostart(app) {
                    eprintln!("Failed to toggle autostart: {error}");
                } else if let Some(item) = app.menu().and_then(|menu| menu.get("autostart"))
                    && let Some(check_item) = item.as_check_menuitem()
                {
                    let enabled = is_autostart_enabled(app);
                    let _ = check_item.set_checked(enabled);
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

    Ok(())
}
