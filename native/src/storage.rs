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
// El documento activo vive en Drawer. Su posición en tabs queda vacía hasta el cambio.
#[derive(Default)]
pub struct Tab {
    pub db: Project,
    pub source: Option<(PathBuf, String)>,
    pub changed: bool,
    directory: Option<PathBuf>,
    past: Vec<Project>,
    future: Vec<Project>,
    selected: HashSet<String>,
    filter: String,
    section: usize,
    sidebar: bool,
    zoom: f32,
    pan: Vec2,
    fit: bool,
    hand: bool,
    show_code: bool,
    message: String,
}
impl Drawer {
    fn swap_tab(&mut self, i: usize) {
        let tab = &mut self.tabs[i];
        macro_rules! swap { ($($field:ident),*) => {$(std::mem::swap(&mut tab.$field,&mut self.$field);)*} }
        swap!(
            db, source, changed, directory, past, future, selected, filter, section, sidebar, zoom,
            pan, fit, hand, show_code, message
        );
        self.drag = None;
        self.transition = None;
        self.fit_selection = false;
    }
    pub fn tab_info(&self, i: usize) -> (&Project, bool, Option<&Path>) {
        let t = &self.tabs[i];
        let (db, changed, source) = if self.active == i {
            (&self.db, self.changed, &self.source)
        } else {
            (&t.db, t.changed, &t.source)
        };
        (db, changed, source.as_ref().map(|s| s.0.as_path()))
    }
    pub fn switch_tab(&mut self, i: usize) {
        if i != self.active {
            self.swap_tab(self.active);
            self.swap_tab(i);
            self.active = i;
        }
        self.home = false;
        if self.section == 3 {
            self.refresh_files();
        }
    }
    pub fn unsaved(&self) -> bool {
        self.changed || self.tabs.iter().any(|t| t.changed)
    }
    pub fn close_tab(&mut self) {
        self.swap_tab(self.active);
        self.tabs.remove(self.active);
        if self.tabs.is_empty() {
            self.active = 0;
            self.home = true;
            if let Some(dir) = self.folder.clone() {
                self.browse(dir);
            }
        } else {
            self.active = self.active.min(self.tabs.len() - 1);
            self.swap_tab(self.active);
            if self.section == 3 {
                self.refresh_files();
            }
        }
    }
    pub fn save_all(&mut self) -> Result<bool, String> {
        while self.unsaved() {
            if !self.changed {
                if let Some(i) = self.tabs.iter().position(|t| t.changed) {
                    self.switch_tab(i);
                }
            }
            if !self.save(false)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
    pub fn project_dir(&self) -> Option<&Path> {
        self.directory
            .as_deref()
            .into_iter()
            .chain(self.source.as_ref().and_then(|(p, _)| p.parent()))
            .chain(self.folder.as_deref())
            .chain(self.prefs.folders.iter().map(PathBuf::as_path))
            .find(|p| p.is_dir())
    }
    pub fn refresh_files(&mut self) {
        self.projects.clear();
        if let Some(dir) = self.project_dir() {
            match project_files(dir) {
                Ok(files) => self.projects = files,
                Err(e) => self.message = e.to_string(),
            }
        }
    }
    pub fn open(&mut self, path: PathBuf) -> Result<(), String> {
        let real = path.canonicalize().map_err(err)?;
        if let Some(i) = (0..self.tabs.len()).find(|&i| {
            self.tab_info(i)
                .2
                .is_some_and(|p| p == path || p.canonicalize().is_ok_and(|p| p == real))
        }) {
            self.switch_tab(i);
            self.refresh_files();
            return Ok(());
        }
        let data = fs::read_to_string(&path).map_err(err)?;
        let db = Project::parse(&data)?;
        let source = if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("dbdrawer"))
        {
            Some((path.clone(), data))
        } else {
            None
        };
        let dir = path.parent().map(Path::to_owned);
        self.load(db, source);
        self.directory = dir;
        Ok(())
    }
    pub fn load(&mut self, db: Project, source: Option<(PathBuf, String)>) {
        let dir = if self.home {
            self.folder.as_deref().filter(|p| p.is_dir()).or_else(|| {
                self.prefs
                    .folders
                    .iter()
                    .find(|p| p.is_dir())
                    .map(PathBuf::as_path)
            })
        } else {
            self.project_dir()
        }
        .map(Path::to_owned);
        if !self.tabs.is_empty() {
            self.swap_tab(self.active);
        }
        self.active = self.tabs.len();
        self.tabs.push(Tab::default());
        self.directory = dir;
        self.source = source;
        self.db = db;
        self.home = false;
        self.fit = true;
        self.sidebar = true;
        self.show_code = true;
        self.zoom = 1.;
        self.message.clear();
    }
    pub fn pick(&mut self) {
        let mut dlg = rfd::FileDialog::new().add_filter("DBDrawer", &["dbdrawer", "json"]);
        if let Some(dir) = self.project_dir() {
            dlg = dlg.set_directory(dir);
        }
        if let Some(path) = dlg.pick_file() {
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
            if let Some(dir) = self.project_dir() {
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
        if copy || self.source.is_none() {
            self.directory = path.parent().map(Path::to_owned);
            if self.section == 3 {
                self.refresh_files();
            }
        }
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
        match project_files(&path) {
            Ok(files) => {
                self.projects = files;
                self.prefs.folders.retain(|p| p != &path);
                self.prefs.folders.insert(0, path.clone());
                self.folder = Some(path);
                self.message = self.prefs.store().err().unwrap_or_default()
            }
            Err(e) => self.message = e.to_string(),
        }
    }
}

fn project_files(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut files = fs::read_dir(dir)?
        .flatten()
        .map(|f| f.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("dbdrawer"))
        })
        .collect::<Vec<_>>();
    files.sort();
    Ok(files)
}
