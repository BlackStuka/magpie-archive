#![allow(linker_messages)]

use tauri::Manager;

mod app;
pub mod protocol;
pub mod security;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            app.manage(app::runtime::SecurityRuntime::initialize()?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![app::commands::get_app_info])
        .run(tauri::generate_context!())
        .unwrap_or_else(|error| {
            eprintln!("failed to run Magpie: {error}");
            std::process::exit(1);
        });
}
