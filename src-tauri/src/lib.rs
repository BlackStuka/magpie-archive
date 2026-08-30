#![allow(linker_messages)]

use tauri::Manager;

mod app;
pub mod discovery;
pub mod protocol;
pub mod security;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            app.manage(app::runtime::SecurityRuntime::initialize(
                app.handle().clone(),
            )?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app::commands::get_app_info,
            app::commands::get_nearby_devices,
            app::commands::connect_manual,
        ])
        .run(tauri::generate_context!())
        .unwrap_or_else(|error| {
            eprintln!("failed to run Magpie: {error}");
            std::process::exit(1);
        });
}
