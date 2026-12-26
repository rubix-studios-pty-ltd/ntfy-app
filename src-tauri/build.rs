use std::env::var;

use tauri_build::build;

fn main() {
    if var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg=/IGNORE:4099");
    }

    build();
}
