pub fn is_flatpak() -> bool {
    cfg!(target_os = "linux") && std::path::Path::new("/.flatpak-info").exists()
}

pub fn is_aur() -> bool {
    cfg!(target_os = "linux")
        && std::env::current_exe()
            .is_ok_and(|path| path == std::path::Path::new("/usr/bin/ntfy_app"))
        && std::path::Path::new("/usr/share/ntfy-app/aur").is_file()
}

pub fn is_package_managed() -> bool {
    is_flatpak() || is_aur()
}
