use std::time::Duration;

use tauri::async_runtime::spawn;
use tauri::plugin::Builder as PluginBuilder;
use tauri::{Builder, Manager, Wry, generate_context};
use tauri_plugin_autostart::Builder as AutostartBuilder;
use tauri_plugin_global_shortcut::Builder as GlobalShortcutBuilder;
use tauri_plugin_updater::Builder as UpdaterBuilder;
use tauri_plugin_window_state::Builder as WindowStateBuilder;
use tokio::time::interval;

mod automation;
mod autostart;
mod commands;
mod db;
mod modules;
mod ntfy;
mod platform;
mod storage;
mod tray;
mod windows;

use db::DbState;
use ntfy::service::ServiceState;
use windows::main::{setup_window_events, show_main_window};

pub fn run() {
    let builder = Builder::default()
        .plugin(GlobalShortcutBuilder::new().build())
        .plugin(
            PluginBuilder::<Wry>::new("local-navigation")
                .on_navigation(|_webview, url| {
                    (url.scheme() == "tauri" && url.host_str() == Some("localhost"))
                        || (matches!(url.scheme(), "http" | "https")
                            && url.host_str() == Some("tauri.localhost")
                            && url.port().is_none())
                        || (cfg!(debug_assertions)
                            && url.scheme() == "http"
                            && url.host_str() == Some("localhost")
                            && url.port() == Some(5173))
                })
                .build(),
        )
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            show_main_window(app);
        }))
        .plugin(AutostartBuilder::new().app_name("Ntfy").build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init());

    let builder = if platform::is_package_managed() {
        builder
    } else {
        builder.plugin(UpdaterBuilder::new().build())
    };

    builder
        .plugin(WindowStateBuilder::default().build())
        .invoke_handler(commands::handler())
        .on_window_event(setup_window_events)
        .setup(|app| {
            app.manage(db::init(app.handle())?);
            app.manage(ServiceState::new()?);

            storage::legacy::clear_browser_profile(app.handle())?;
            tray::system::setup_tray(app)?;

            let handle = app.handle().clone();

            spawn(async move {
                let state = handle.state::<ServiceState>();

                let _gate = state.gate.lock().await;

                if ntfy::service::start(&handle).await.is_err() {
                    eprintln!("Cannot start the native notification service");
                }

                if db::run(handle.state::<DbState>(), |connection| {
                    db::repo::cleanup_logs(connection, 30, 1000)
                })
                .await
                .is_err()
                {
                    eprintln!("Cannot apply automation log retention");
                }
            });

            let maintenance = app.handle().clone();

            spawn(async move {
                let mut interval = interval(Duration::from_secs(15 * 60));

                interval.tick().await;

                loop {
                    interval.tick().await;

                    if let Err(error) = db::run(maintenance.state::<DbState>(), |connection| {
                        db::repo::cleanup_logs(connection, 30, 1000)?;
                        db::repo::ntfy::cleanup(connection)
                    })
                    .await
                    {
                        eprintln!("Database retention failed: {error}");
                    }
                }
            });

            Ok(())
        })
        .run(generate_context!())
        .expect("Error while building application");
}
