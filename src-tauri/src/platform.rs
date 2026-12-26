use std::env::current_exe;
use std::path::Path;

#[cfg(target_os = "windows")]
use std::ptr::null_mut;

#[cfg(target_os = "windows")]
pub fn is_msix() -> bool {
    const ERROR_INSUFFICIENT_BUFFER: i32 = 122;
    const APPMODEL_ERROR_NO_PACKAGE: i32 = 15700;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        #[link_name = "GetCurrentPackageFullName"]
        fn get_current_package_full_name(length: *mut u32, name: *mut u16) -> i32;
    }

    let mut length = 0u32;

    let result = unsafe { get_current_package_full_name(&mut length, null_mut()) };

    match result {
        ERROR_INSUFFICIENT_BUFFER => true,
        APPMODEL_ERROR_NO_PACKAGE => false,

        error => {
            eprintln!("Failed to determine Windows package identity: {error}");

            true
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn is_msix() -> bool {
    false
}

pub fn is_flatpak() -> bool {
    cfg!(target_os = "linux") && Path::new("/.flatpak-info").exists()
}

pub fn is_aur() -> bool {
    cfg!(target_os = "linux")
        && current_exe().is_ok_and(|path| path == Path::new("/usr/bin/ntfy_app"))
        && Path::new("/usr/share/ntfy-app/aur").is_file()
}

pub fn is_package_managed() -> bool {
    is_msix() || is_flatpak() || is_aur()
}
