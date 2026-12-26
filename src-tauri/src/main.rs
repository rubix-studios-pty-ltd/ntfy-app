#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
use std::env::set_var;

use tauri::async_runtime::set;
use tokio::runtime::Builder;

fn main() {
    #[cfg(target_os = "linux")]
    unsafe {
        set_var("GDK_BACKEND", "wayland,x11");
    }

    let runtime = Builder::new_multi_thread()
        .enable_all()
        .thread_name("ntfy-worker")
        .thread_stack_size(8 * 1024 * 1024)
        .build()
        .expect("Cannot initialise the Ntfy async runtime");

    set(runtime.handle().clone());

    ntfy_core::run();

    drop(runtime);
}
