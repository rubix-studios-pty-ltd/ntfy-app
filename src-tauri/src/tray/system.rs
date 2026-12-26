#[cfg(not(target_os = "linux"))]
use tauri::AppHandle;

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod platform;

#[cfg(not(target_os = "linux"))]
#[path = "native.rs"]
mod platform;

pub use platform::{setup_tray, sync_tray_label};

#[cfg(target_os = "linux")]
pub use platform::tray_available;

#[cfg(not(target_os = "linux"))]
pub fn tray_available(_app: &AppHandle) -> bool {
    true
}
