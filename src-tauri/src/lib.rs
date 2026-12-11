mod commands;
mod detectors;
mod model;
mod packages;
mod shell;
mod winget;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::scan_environment,
            commands::install_version,
            commands::switch_version,
            commands::remove_version,
            commands::remove_global_package,
            commands::catalog_available,
            commands::scan_catalog,
            commands::install_catalog_item,
            commands::remove_catalog_item,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
