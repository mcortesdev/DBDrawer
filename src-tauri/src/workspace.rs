use serde::Serialize;
use std::{
    collections::HashSet,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;
use tempfile::NamedTempFile;

type Result<T> = std::result::Result<T, String>;
#[derive(Default)]
pub struct Files(Mutex<HashSet<PathBuf>>);

#[derive(Default)]
pub struct LastExport(Mutex<Option<PathBuf>>);

fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn filename(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
fn valid_name(s: &str) -> bool {
    !s.is_empty()
        && s == s.trim()
        && !s.ends_with('.')
        && !s.starts_with('.')
        && !s
            .chars()
            .any(|c| c.is_control() || "/\\:*?\"<>|".contains(c))
}

fn write_file(path: &Path, content: &str, previous: Option<&str>) -> Result<()> {
    let mut tmp = NamedTempFile::new_in(path.parent().ok_or("Ruta inválida")?).map_err(error)?;
    tmp.write_all(content.as_bytes()).map_err(error)?;
    tmp.as_file().sync_all().map_err(error)?;
    if let Some(old) = previous {
        if path.is_symlink() || fs::read_to_string(path).map_err(error)? != old {
            return Err(
                "El archivo cambió en disco. Guarda una copia antes de volver a abrirlo.".into(),
            );
        }
        tmp.persist(path).map_err(error)?;
    } else {
        tmp.persist_noclobber(path).map_err(|e| {
            if e.error.kind() == std::io::ErrorKind::AlreadyExists {
                "Ya existe un proyecto con ese nombre. Elige otro.".to_string()
            } else {
                error(e)
            }
        })?;
    }
    Ok(())
}

fn registry(app: &AppHandle) -> Result<PathBuf> {
    let dir = app.path().app_config_dir().map_err(error)?;
    fs::create_dir_all(&dir).map_err(error)?;
    Ok(dir.join("workspaces.json"))
}
fn recent(app: &AppHandle) -> Result<Vec<PathBuf>> {
    let path = registry(app)?;
    if !path.try_exists().map_err(error)? {
        return Ok(vec![]);
    }
    serde_json::from_str(&fs::read_to_string(path).map_err(error)?).map_err(error)
}
fn remember(app: &AppHandle, folder: PathBuf, add: bool) -> Result<()> {
    let path = registry(app)?;
    let old = if path.try_exists().map_err(error)? {
        Some(fs::read_to_string(&path).map_err(error)?)
    } else {
        None
    };
    let mut dirs = recent(app)?;
    dirs.retain(|d| *d != folder);
    if add {
        dirs.insert(0, folder)
    }
    write_file(
        &path,
        &serde_json::to_string(&dirs).map_err(error)?,
        old.as_deref(),
    )
}

#[derive(Serialize)]
pub struct Space {
    path: PathBuf,
    name: String,
    count: Option<usize>,
}
fn projects(folder: &Path) -> Result<Vec<PathBuf>> {
    let mut files = vec![];
    for entry in fs::read_dir(folder).map_err(error)? {
        let entry = entry.map_err(error)?;
        if entry.file_type().map_err(error)?.is_file()
            && entry
                .path()
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("dbdrawer"))
        {
            files.push(entry.path())
        }
    }
    files.sort();
    Ok(files)
}
#[tauri::command]
pub async fn workspaces(app: AppHandle) -> Result<Vec<Space>> {
    Ok(recent(&app)?
        .into_iter()
        .map(|path| Space {
            name: filename(&path),
            count: projects(&path).ok().map(|v| v.len()),
            path,
        })
        .collect())
}
#[tauri::command]
pub fn forget_workspace(app: AppHandle, folder: PathBuf) -> Result<()> {
    remember(&app, folder, false)
}
#[tauri::command]
pub async fn pick_workspace(app: AppHandle, name: Option<String>) -> Result<Option<PathBuf>> {
    let title = if name.is_some() {
        "Elige dónde crear el espacio"
    } else {
        "Abrir espacio de trabajo"
    };
    let Some(folder) = rfd::AsyncFileDialog::new()
        .set_title(title)
        .pick_folder()
        .await
    else {
        return Ok(None);
    };
    let mut path = folder.path().to_owned();
    if let Some(name) = name {
        if !valid_name(&name) {
            return Err("Nombre de carpeta inválido.".into());
        }
        path.push(name);
        fs::create_dir(&path).map_err(error)?;
    }
    remember(&app, path.clone(), true)?;
    Ok(Some(path))
}

#[derive(Serialize)]
pub struct Project {
    path: PathBuf,
    name: String,
    engine: Option<String>,
    count: Option<usize>,
}
#[tauri::command]
pub async fn workspace_projects(app: AppHandle, folder: PathBuf) -> Result<Vec<Project>> {
    if !recent(&app)?.contains(&folder) {
        return Err("Selecciona la carpeta de nuevo.".into());
    }
    let files = projects(&folder)?;
    Ok(files
        .into_iter()
        .map(|path| {
            let json = fs::read(&path)
                .ok()
                .and_then(|data| serde_json::from_slice::<serde_json::Value>(&data).ok())
                .unwrap_or_default();
            Project {
                name: json["name"]
                    .as_str()
                    .map(String::from)
                    .unwrap_or_else(|| filename(&path)),
                engine: json["engine"].as_str().map(String::from),
                count: json["tables"].as_array().map(Vec::len),
                path,
            }
        })
        .collect())
}

#[derive(Serialize)]
pub struct Document {
    path: PathBuf,
    content: String,
}
#[tauri::command]
pub async fn open_document(
    app: AppHandle,
    files: State<'_, Files>,
    path: Option<PathBuf>,
) -> Result<Option<Document>> {
    let path = if let Some(p) = path {
        if !recent(&app)?
            .iter()
            .any(|dir| p.parent() == Some(dir.as_path()))
            || !p
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("dbdrawer"))
        {
            return Err("Proyecto fuera del espacio.".into());
        }
        p
    } else {
        let Some(file) = rfd::AsyncFileDialog::new()
            .add_filter("DBDrawer", &["dbdrawer", "json"])
            .pick_file()
            .await
        else {
            return Ok(None);
        };
        file.path().to_owned()
    };
    if path.is_symlink() || !path.is_file() {
        return Err("Archivo de proyecto no disponible.".into());
    }
    let content = fs::read_to_string(&path).map_err(error)?;
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("dbdrawer"))
    {
        files.0.lock().map_err(error)?.insert(path.clone());
    }
    Ok(Some(Document { path, content }))
}
#[tauri::command]
pub async fn create_document(
    app: AppHandle,
    files: State<'_, Files>,
    folder: Option<PathBuf>,
    name: String,
    content: String,
) -> Result<Option<PathBuf>> {
    if !valid_name(&name) {
        return Err("Nombre de proyecto inválido.".into());
    }
    let file = format!("{name}.dbdrawer");
    let path = if let Some(dir) = folder {
        if !recent(&app)?.contains(&dir) {
            return Err("Selecciona la carpeta de nuevo.".into());
        }
        dir.join(file)
    } else {
        let Some(handle) = rfd::AsyncFileDialog::new()
            .set_file_name(file)
            .add_filter("DBDrawer", &["dbdrawer"])
            .save_file()
            .await
        else {
            return Ok(None);
        };
        handle.path().with_extension("dbdrawer")
    };
    write_file(&path, &content, None)?;
    files.0.lock().map_err(error)?.insert(path.clone());
    Ok(Some(path))
}
#[tauri::command]
pub async fn save_document(
    files: State<'_, Files>,
    path: PathBuf,
    content: String,
    previous: String,
) -> Result<()> {
    let allowed = files.0.lock().map_err(error)?;
    if !allowed.contains(&path) {
        return Err("Vuelve a abrir el proyecto.".into());
    }
    write_file(&path, &content, Some(&previous))
}

#[derive(serde::Deserialize)]
struct Export {
    project: Option<PathBuf>,
    name: String,
    ext: String,
}

// A single JSON line followed by the original bytes avoids serializing images as arrays.
fn parse_export(buffer: &[u8]) -> Result<(Export, &[u8])> {
    let mut parts = buffer.splitn(2, |b| *b == b'\n');
    let meta: Export = serde_json::from_slice(parts.next().unwrap_or_default()).map_err(error)?;
    let bytes = parts.next().unwrap_or_default();
    if !valid_name(&meta.name)
        || !matches!(meta.ext.as_str(), "sql" | "png" | "svg" | "pdf" | "json")
        || bytes.is_empty()
    {
        return Err("Exportación inválida.".into());
    }
    Ok((meta, bytes))
}

fn export_directory(files: &Files, project: &Path) -> Result<PathBuf> {
    if !files.0.lock().map_err(error)?.contains(project) {
        return Err("Vuelve a abrir el proyecto.".into());
    }
    let parent = project.parent().ok_or("Ruta de proyecto inválida")?;
    let folder = parent.join("export");
    if !folder.exists() {
        // Do not recreate a removed project tree. A read-only project can still export elsewhere.
        let _ = fs::create_dir(&folder);
    }
    Ok(if folder.is_dir() {
        folder
    } else {
        parent.to_owned()
    })
}

fn write_export(selected: &Path, ext: &str, bytes: &[u8]) -> Result<PathBuf> {
    let mut path = selected.to_owned();
    let append = path.extension().is_none();
    if append {
        path.set_extension(ext);
    }
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(ext))
    {
        return Err(format!("El nombre debe terminar en .{ext}."));
    }
    let mut tmp = NamedTempFile::new_in(path.parent().ok_or("Ruta inválida")?).map_err(error)?;
    tmp.write_all(bytes).map_err(error)?;
    tmp.as_file().sync_all().map_err(error)?;
    // Overwrite confirmation in the native dialog only covers the exact selected path.
    if append {
        tmp.persist_noclobber(&path).map_err(|e| {
            if e.error.kind() == std::io::ErrorKind::AlreadyExists {
                format!(
                    "Ya existe {}. Selecciona el archivo para reemplazarlo.",
                    filename(&path)
                )
            } else {
                error(e)
            }
        })?;
    } else {
        tmp.persist(&path).map_err(error)?;
    }
    Ok(path)
}

#[tauri::command]
pub async fn save_export(
    window: tauri::Window,
    files: State<'_, Files>,
    last: State<'_, LastExport>,
    request: tauri::ipc::Request<'_>,
) -> Result<Option<PathBuf>> {
    let tauri::ipc::InvokeBody::Raw(buffer) = request.body() else {
        return Err("Faltan los datos de exportación.".into());
    };
    let (meta, bytes) = parse_export(buffer)?;
    let dir = match meta.project {
        Some(path) => Some(export_directory(&files, &path)?),
        None => window.path().document_dir().ok(),
    };
    let mut dialog = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .set_title("Guardar exportación como")
        .add_filter(meta.ext.to_uppercase(), &[&meta.ext])
        .set_file_name(format!("{}.{}", meta.name, meta.ext));
    if let Some(folder) = dir.filter(|p| p.is_dir()) {
        dialog = dialog.set_directory(folder);
    }
    let Some(file) = dialog.save_file().await else {
        return Ok(None);
    };
    let path = write_export(file.path(), &meta.ext, bytes)?;
    *last.0.lock().map_err(error)? = Some(path.clone());
    Ok(Some(path))
}

// The webview may only open the latest successful export, never an arbitrary path.
fn export_target(last: &LastExport, path: &Path, folder: bool) -> Result<PathBuf> {
    if last.0.lock().map_err(error)?.as_deref() != Some(path) {
        return Err("Esta exportación ya no está disponible.".into());
    }
    if folder {
        let dir = path.parent().ok_or("Ruta inválida")?;
        if !dir.is_dir() {
            return Err("La carpeta ya no está disponible.".into());
        }
        return Ok(dir.to_owned());
    }
    if path.is_symlink() || !path.is_file() {
        return Err("El archivo ya no está disponible en esta ubicación.".into());
    }
    Ok(path.to_owned())
}

#[tauri::command]
pub async fn open_export(
    app: AppHandle,
    last: State<'_, LastExport>,
    path: PathBuf,
    folder: bool,
) -> Result<()> {
    let target = export_target(&last, &path, folder)?;
    app.opener()
        .open_path(target.to_string_lossy(), None::<String>)
        .map_err(error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_only_the_last_saved_export() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("selección final.pdf");
        let last = LastExport::default();
        write_export(&path, "pdf", b"contenido").unwrap();
        assert!(export_target(&last, &path, false).is_err());
        *last.0.lock().unwrap() = Some(path.clone());
        assert_eq!(export_target(&last, &path, false).unwrap(), path);
        assert_eq!(export_target(&last, &path, true).unwrap(), root.path());
        assert!(export_target(&last, &root.path().join("otro.pdf"), true).is_err());
        fs::remove_file(&path).unwrap();
        assert!(export_target(&last, &path, false).is_err());
        assert_eq!(export_target(&last, &path, true).unwrap(), root.path());
    }

    #[test]
    fn export_folder_belongs_to_the_open_project() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("Tienda.dbdrawer");
        let files = Files::default();
        let folder = root.path().join("export");
        assert!(export_directory(&files, &path).is_err());
        assert!(!folder.exists());
        files.0.lock().unwrap().insert(path.clone());
        assert_eq!(export_directory(&files, &path).unwrap(), folder);
        assert!(folder.is_dir());
        assert_eq!(export_directory(&files, &path).unwrap(), folder);
    }

    #[test]
    fn export_payload_and_destination() {
        let root = tempfile::tempdir().unwrap();
        let contents = b"\n\0\xff\x89PNG\r\n";
        for ext in ["sql", "svg", "png", "pdf", "json"] {
            let mut buffer = serde_json::to_vec(&serde_json::json!({
                "name":"ventas", "ext":ext, "project":"C:/Proyectos/México/ventas.dbdrawer"
            }))
            .unwrap();
            buffer.push(b'\n');
            buffer.extend_from_slice(contents);
            let (meta, bytes) = parse_export(&buffer).unwrap();
            assert_eq!(bytes, contents);
            assert_eq!(meta.ext, ext);
            let selected = root.path().join("otro nombre");
            let path = write_export(&selected, ext, bytes).unwrap();
            assert_eq!(path, selected.with_extension(ext));
            assert!(write_export(&selected, ext, b"otra").is_err());
            assert_eq!(fs::read(&path).unwrap(), contents);
            write_export(&path, ext, b"nuevo").unwrap();
            assert_eq!(fs::read(path).unwrap(), b"nuevo");
        }
        assert!(write_export(&root.path().join("ventas.dbdrawer"), "sql", contents).is_err());
        assert!(parse_export(b"{}").is_err());
    }

    #[test]
    fn project_files() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("prueba.dbdrawer");
        write_file(&path, "uno", None).unwrap();
        assert!(write_file(&path, "otro", None).is_err());
        write_file(&path, "dos", Some("uno")).unwrap();
        assert!(write_file(&path, "tres", Some("uno")).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "dos");
        fs::write(root.path().join("otro.json"), "{}").unwrap();
        assert_eq!(projects(root.path()).unwrap(), vec![path]);
        for name in ["..", "a/b", "a\\b", "a:", ""] {
            assert!(!valid_name(name))
        }
    }
}
