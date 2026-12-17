use super::*;
use std::io::Write;
pub fn config() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_default()
        .join("com.mcortes.dbdrawer")
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Prefs {
    pub grid: bool,
    pub snap: bool,
    pub types: bool,
    pub mini: bool,
    pub speed: f32,
    pub engine: String,
    pub folders: Vec<PathBuf>,
    pub keys: Vec<String>,
}
pub const SHORTCUTS: [(&str, &str); 12] = [
    ("Guardar", "Ctrl+S"),
    ("Abrir", "Ctrl+O"),
    ("Nueva tabla", "T"),
    ("Relación", "R"),
    ("Agrupar", "Ctrl+G"),
    ("Organizar", "A"),
    ("Encuadrar", "F"),
    ("Panel", "B"),
    ("Deshacer", "Ctrl+Z"),
    ("Rehacer", "Ctrl+Y"),
    ("Exportar", "Ctrl+E"),
    ("Nuevo proyecto", "Ctrl+N"),
];
impl Default for Prefs {
    fn default() -> Self {
        Self {
            grid: true,
            snap: false,
            types: true,
            mini: true,
            speed: 1.,
            engine: "PostgreSQL".into(),
            folders: vec![],
            keys: SHORTCUTS.iter().map(|k| k.1.into()).collect(),
        }
    }
}
impl Prefs {
    pub fn load() -> Self {
        let dir = config();
        let mut p: Self = fs::read(dir.join("native.json"))
            .ok()
            .and_then(|v| serde_json::from_slice(&v).ok())
            .unwrap_or_else(|| {
                let mut p = Self::default();
                p.folders = fs::read(dir.join("workspaces.json"))
                    .ok()
                    .and_then(|v| serde_json::from_slice(&v).ok())
                    .unwrap_or_default();
                p
            });
        if p.keys.len() != SHORTCUTS.len() {
            p.keys = Self::default().keys
        }
        p
    }
    pub fn store(&self) -> Result<(), String> {
        let dir = config();
        fs::create_dir_all(&dir).map_err(err)?;
        let path = dir.join("native.json");
        let old = fs::read(&path).ok();
        write(
            &path,
            &serde_json::to_vec_pretty(self).map_err(err)?,
            old.as_deref(),
        )
    }
}
pub fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
pub fn write(path: &Path, data: &[u8], previous: Option<&[u8]>) -> Result<(), String> {
    let mut tmp =
        tempfile::NamedTempFile::new_in(path.parent().ok_or("Ruta inválida")?).map_err(err)?;
    tmp.write_all(data).map_err(err)?;
    tmp.as_file().sync_all().map_err(err)?;
    if let Some(old) = previous {
        if path.is_symlink() || fs::read(path).map_err(err)? != old {
            return Err("El archivo cambió en disco. Guarda una copia.".into());
        }
        tmp.persist(path).map_err(err)?;
    } else {
        tmp.persist_noclobber(path).map_err(err)?;
    }
    Ok(())
}
impl Drawer {
    pub fn open(&mut self, path: PathBuf) -> Result<(), String> {
        let data = fs::read_to_string(&path).map_err(err)?;
        let db = Project::parse(&data)?;
        let source = if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("dbdrawer"))
        {
            Some((path, data))
        } else {
            None
        };
        self.load(db, source);
        Ok(())
    }
    pub fn load(&mut self, db: Project, source: Option<(PathBuf, String)>) {
        self.source = source;
        self.db = db;
        self.home = false;
        self.past.clear();
        self.future.clear();
        self.changed = false;
        self.selected.clear();
        self.fit = true;
        self.filter.clear();
        self.drag = None;
        self.message.clear();
        self.section = 0;
    }
    pub fn pick(&mut self) {
        if self.changed {
            self.message = "Guarda el proyecto antes de abrir otro.".into();
            return;
        }
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("DBDrawer", &["dbdrawer", "json"])
            .pick_file()
        {
            if let Err(e) = self.open(path) {
                self.message = e
            }
        }
    }
    pub fn save(&mut self, copy: bool) -> Result<bool, String> {
        self.db.validate()?;
        let data = serde_json::to_string_pretty(&self.db).map_err(err)?;
        let path = if !copy && self.source.is_some() {
            let (path, old) = self.source.as_ref().unwrap();
            write(path, data.as_bytes(), Some(old.as_bytes()))?;
            path.clone()
        } else {
            let mut dlg = rfd::FileDialog::new()
                .add_filter("DBDrawer", &["dbdrawer"])
                .set_file_name(format!("{}.dbdrawer", self.db.name));
            if let Some(dir) = &self.folder {
                dlg = dlg.set_directory(dir)
            }
            let Some(mut path) = dlg.save_file() else {
                return Ok(false);
            };
            if path.extension().is_none() {
                path.set_extension("dbdrawer");
            }
            write(&path, data.as_bytes(), None)?;
            path
        };
        self.source = Some((path, data));
        self.changed = false;
        self.message.clear();
        Ok(true)
    }
    pub fn commit(&mut self, old: Project) {
        if self.past.len() >= 60 {
            self.past.remove(0);
        }
        self.past.push(old);
        self.future.clear();
        self.modified()
    }
    pub fn modified(&mut self) {
        self.changed = true;
        self.message.clear();
        self.selected.retain(|id| {
            self.db.tables.iter().any(|t| &t.id == id)
                || self.db.programs.iter().any(|p| &p.id == id)
        });
        if self.source.is_some() {
            if let Err(e) = self.save(false) {
                self.message = e
            }
        }
    }
    pub fn history(&mut self, redo: bool) {
        let (from, to) = if redo {
            (&mut self.future, &mut self.past)
        } else {
            (&mut self.past, &mut self.future)
        };
        if let Some(db) = from.pop() {
            to.push(std::mem::replace(&mut self.db, db));
            self.modified()
        }
    }
    pub fn browse(&mut self, path: PathBuf) {
        let result = fs::read_dir(&path);
        match result {
            Ok(files) => {
                self.projects = files
                    .flatten()
                    .map(|f| f.path())
                    .filter(|p| {
                        p.is_file()
                            && p.extension()
                                .is_some_and(|e| e.eq_ignore_ascii_case("dbdrawer"))
                    })
                    .collect();
                self.projects.sort();
                self.prefs.folders.retain(|p| p != &path);
                self.prefs.folders.insert(0, path.clone());
                self.folder = Some(path);
                self.message = self.prefs.store().err().unwrap_or_default()
            }
            Err(e) => self.message = e.to_string(),
        }
    }
}
