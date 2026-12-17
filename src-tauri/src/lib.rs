mod updates;
mod workspace;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(updates::Available::default())
        .manage(workspace::Files::default())
        .manage(workspace::LastExport::default())
        .invoke_handler(tauri::generate_handler![
            updates::check_update,
            updates::install_update,
            workspace::workspaces,
            workspace::pick_workspace,
            workspace::forget_workspace,
            workspace::workspace_projects,
            workspace::open_document,
            workspace::create_document,
            workspace::save_export,
            workspace::open_export,
            workspace::save_document
        ])
        .plugin(tauri_plugin_opener::init())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
