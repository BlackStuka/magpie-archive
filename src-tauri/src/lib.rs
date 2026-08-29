#![allow(linker_messages)]

mod app;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![app::commands::get_app_info])
        .run(tauri::generate_context!())
        .unwrap_or_else(|error| {
            eprintln!("failed to run Magpie: {error}");
            std::process::exit(1);
        });
}
