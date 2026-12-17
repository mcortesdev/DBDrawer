use std::{sync::Mutex, time::Duration};
use tauri::{AppHandle, State, ipc::Channel};
use tauri_plugin_updater::{Update, UpdaterExt};

#[derive(Default)]
pub struct Available(Mutex<Option<Update>>);

const SOURCE: &str = "https://github.com/mcortesdev/DBDrawer/releases/download/";

#[derive(serde::Serialize)]
pub struct UpdateInfo {
    version: String,
    notes: Option<String>,
}

#[tauri::command]
pub async fn check_update(
    app: AppHandle,
    available: State<'_, Available>,
) -> Result<Option<UpdateInfo>, String> {
    let updater = app
        .updater_builder()
        .timeout(Duration::from_secs(12))
        .build()
        .map_err(|e| e.to_string())?;
    let update = updater.check().await.map_err(|e| e.to_string())?;
    if let Some(next) = &update {
        if !next.download_url.as_str().starts_with(SOURCE) {
            return Err("Origen de actualización no permitido.".into());
        }
    }
    let info = update.as_ref().map(|next| UpdateInfo {
        version: next.version.clone(),
        notes: next.body.clone(),
    });
    *available.0.lock().unwrap() = update;
    Ok(info)
}

#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    available: State<'_, Available>,
    version: String,
    progress: Channel<u8>,
) -> Result<(), String> {
    // La interfaz confirma la versión. La URL y la firma permanecen en Rust.
    let mut update = available
        .0
        .lock()
        .unwrap()
        .take_if(|next| next.version == version)
        .ok_or("Vuelve a buscar actualizaciones.")?;
    update.timeout = Some(Duration::from_secs(600));
    let mut downloaded = 0u64;
    let mut last = 0;
    update
        .download_and_install(
            |chunk, total| {
                downloaded += chunk as u64;
                if let Some(size) = total.filter(|size| *size > 0) {
                    let percent = (downloaded * 100 / size).min(99) as u8;
                    if percent > last {
                        last = percent;
                        let _ = progress.send(percent);
                    }
                }
            },
            || {
                let _ = progress.send(100);
            },
        )
        .await
        .map_err(|e| e.to_string())?;
    // En Windows el instalador se encarga de cerrar y relanzar la aplicación.
    app.restart()
}
