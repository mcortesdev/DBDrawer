use super::*;
use minisign_verify::{PublicKey, Signature};
use reqwest::blocking::Client;
use semver::Version;
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    process::Command,
    sync::mpsc::{Receiver, channel},
    time::Duration,
};

const SOURCE: &str = "https://github.com/mcortesdev/DBDrawer/releases";
const CURRENT: &str = env!("CARGO_PKG_VERSION");
const MAX: u64 = 256 * 1024 * 1024;

#[derive(Deserialize)]
struct Envelope {
    payload: String,
    signature: String,
}
#[derive(Deserialize)]
struct Manifest {
    version: String,
    tag: String,
    notes: String,
    files: std::collections::HashMap<String, Asset>,
}
#[derive(Deserialize)]
struct Asset {
    size: u64,
    sha256: String,
}
struct Release {
    version: String,
    notes: String,
    url: String,
    name: String,
    asset: Asset,
}

fn package(os: &str, arch: &str) -> Result<&'static str, String> {
    match (os, arch) {
        ("windows", "x86_64") => Ok("DBDrawer-windows-x64.exe"),
        ("linux", "x86_64") => Ok("DBDrawer-linux-amd64.deb"),
        ("macos", "x86_64" | "aarch64") => Ok("DBDrawer-macos-universal.pkg"),
        _ => Err("Esta plataforma no tiene instalador automático.".into()),
    }
}
fn select(mut m: Manifest, current: &str, name: &str) -> Result<Option<Release>, String> {
    let version = Version::parse(&m.version).map_err(err)?;
    let tag_version = m.tag.rsplit('/').next().unwrap_or_default();
    if !version.pre.is_empty()
        || !version.build.is_empty()
        || tag_version.strip_prefix(['v', 'V']).unwrap_or(tag_version) != m.version
        || m.tag.split('/').any(|part| {
            part.is_empty()
                || part == "."
                || part == ".."
                || !part
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
        })
    {
        return Err("Tag de actualización inválido.".into());
    }
    if version <= Version::parse(current).map_err(err)? {
        return Ok(None);
    }
    let asset = m
        .files
        .remove(name)
        .ok_or("Falta el instalador de esta plataforma.")?;
    if !(1..=MAX).contains(&asset.size)
        || asset.sha256.len() != 64
        || !asset.sha256.bytes().all(|c| c.is_ascii_hexdigit())
    {
        return Err("Datos de descarga inválidos.".into());
    }
    Ok(Some(Release {
        version: m.version,
        notes: m.notes,
        url: format!("{SOURCE}/download/{}/{name}", m.tag.replace('/', "%2F")),
        name: name.into(),
        asset,
    }))
}
fn verify(data: &[u8]) -> Result<Manifest, String> {
    let e: Envelope = serde_json::from_slice(data).map_err(|_| "Manifiesto inválido.")?;
    let sig = Signature::decode(&e.signature).map_err(|_| "Firma inválida.")?;
    let pk = PublicKey::from_base64(include_str!("../update.pub").trim()).map_err(err)?;
    pk.verify(e.payload.as_bytes(), &sig, false)
        .map_err(|_| "No se pudo autenticar la actualización.")?;
    serde_json::from_str(&e.payload).map_err(err)
}
fn client(seconds: u64) -> Result<Client, String> {
    Client::builder()
        .https_only(true)
        .user_agent(concat!("DBDrawer/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(seconds))
        .build()
        .map_err(err)
}
fn check() -> Result<Option<Release>, String> {
    let name = package(std::env::consts::OS, std::env::consts::ARCH)?;
    let resp = client(20)?
        .get(format!("{SOURCE}/latest/download/native-latest.json"))
        .send()
        .map_err(|_| "No se pudo consultar GitHub. Comprueba tu conexión.")?;
    if resp.status().as_u16() == 404 {
        return Err("El último release aún no incluye actualizaciones nativas.".into());
    }
    let mut data = vec![];
    resp.error_for_status()
        .map_err(err)?
        .take(1024 * 1024 + 1)
        .read_to_end(&mut data)
        .map_err(err)?;
    if data.len() > 1024 * 1024 {
        return Err("Manifiesto demasiado grande.".into());
    }
    select(verify(&data)?, CURRENT, name)
}
fn copy_verified(
    mut input: impl Read,
    mut out: impl Write,
    asset: &Asset,
    mut progress: impl FnMut(f32),
) -> Result<(), String> {
    let mut total = 0u64;
    let mut hash = Sha256::new();
    let mut buf = [0; 65536];
    loop {
        let n = input.read(&mut buf).map_err(err)?;
        if n == 0 {
            break;
        }
        total += n as u64;
        if total > asset.size {
            return Err("El instalador supera el tamaño firmado.".into());
        }
        hash.update(&buf[..n]);
        out.write_all(&buf[..n]).map_err(err)?;
        progress(total as f32 / asset.size as f32);
    }
    let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if total != asset.size || digest != asset.sha256 {
        return Err("El instalador no coincide con la firma. Se canceló la instalación.".into());
    }
    out.flush().map_err(err)
}
fn install(release: Release, send: impl Fn(Event)) -> Result<(), String> {
    let dir = tempfile::Builder::new()
        .prefix("dbdrawer-")
        .tempdir()
        .map_err(err)?;
    let path = dir.path().join(release.name);
    let response = client(300)?
        .get(release.url)
        .send()
        .map_err(err)?
        .error_for_status()
        .map_err(err)?;
    let file = fs::File::create_new(&path).map_err(err)?;
    copy_verified(response, file, &release.asset, |p| send(Event::Progress(p)))?;
    send(Event::Installing);
    run_installer(&path)
}

#[cfg(windows)]
fn run_installer(path: &Path) -> Result<(), String> {
    let status = Command::new(path).arg("/S").status().map_err(err)?;
    if !status.success() {
        return Err("El instalador no pudo actualizar DBDrawer. Cierra las demás instancias y vuelve a intentarlo.".into());
    }
    let base = dirs::data_local_dir().ok_or("No se encontró AppData local.")?;
    Command::new(base.join("Programs/DBDrawer Native/DBDrawer.exe"))
        .spawn()
        .map_err(err)?;
    Ok(())
}
#[cfg(target_os = "linux")]
fn run_installer(path: &Path) -> Result<(), String> {
    let status = Command::new("/usr/bin/pkexec")
        .args(["/usr/bin/dpkg", "-i"])
        .arg(path)
        .status()
        .map_err(err)?;
    if !status.success() {
        return Err("Instalación cancelada o fallida. Se requiere PolicyKit y un sistema compatible con DEB.".into());
    }
    Command::new("/usr/bin/dbdrawer-native")
        .spawn()
        .map_err(err)?;
    Ok(())
}
#[cfg(target_os = "macos")]
fn run_installer(path: &Path) -> Result<(), String> {
    const INSTALL: &str = r#"on run argv
        do shell script "/usr/sbin/installer -pkg " & quoted form of (item 1 of argv) & " -target /" with administrator privileges
    end run"#;
    let status = Command::new("/usr/bin/osascript")
        .args(["-e", INSTALL])
        .arg(path)
        .status()
        .map_err(err)?;
    if !status.success() {
        return Err("Instalación cancelada o fallida.".into());
    }
    Command::new("/usr/bin/open")
        .args(["-n", "/Applications/DBDrawer.app"])
        .spawn()
        .map_err(err)?;
    Ok(())
}
#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn run_installer(_: &Path) -> Result<(), String> {
    Err("Plataforma no compatible.".into())
}
enum Event {
    Checked(Option<Release>),
    Progress(f32),
    Installing,
    Restart,
    Failed(String),
}
#[derive(Default)]
pub struct Updates {
    rx: Option<Receiver<Event>>,
    release: Option<Release>,
    status: String,
    error: bool,
    dismissed: bool,
    progress: Option<f32>,
}
impl Updates {
    fn worker(
        &mut self,
        ctx: &Context,
        task: impl FnOnce(&dyn Fn(Event)) -> Result<Event, String> + Send + 'static,
    ) {
        let (tx, rx) = channel();
        self.rx = Some(rx);
        self.error = false;
        self.dismissed = false;
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let send = |event| {
                let _ = tx.send(event);
                ctx.request_repaint();
            };
            send(task(&send).unwrap_or_else(Event::Failed));
        });
    }
    pub fn search(&mut self, ctx: &Context) {
        if self.rx.is_some() {
            return;
        }
        self.status = "Consultando GitHub…".into();
        self.release = None;
        self.worker(ctx, |_| check().map(Event::Checked));
    }
    pub fn poll(&mut self, ctx: &Context) {
        while let Some(rx) = &self.rx {
            let event = match rx.try_recv() {
                Ok(e) => e,
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(_) => Event::Failed("Se interrumpió la actualización.".into()),
            };
            match event {
                Event::Progress(p) => {
                    self.progress = Some(p);
                    continue;
                }
                Event::Installing => {
                    self.status = "Instalando…".into();
                    continue;
                }
                Event::Checked(r) => {
                    self.status = r.as_ref().map_or_else(
                        || "Estás al día.".into(),
                        |r| format!("DBDrawer {} disponible", r.version),
                    );
                    self.release = r;
                }
                Event::Failed(e) => {
                    self.error = true;
                    self.status = e;
                }
                Event::Restart => ctx.send_viewport_cmd(ViewportCommand::Close),
            }
            self.rx = None;
            self.progress = None;
        }
    }
    pub fn busy(&self) -> bool {
        self.progress.is_some()
    }
    pub fn failed(&self) -> bool {
        self.error
    }
    pub fn blocking(&self, ctx: &Context) {
        Modal::new(Id::new("updating"))
            .frame(card())
            .show(ctx, |ui| {
                ui.set_width(420.);
                ui.heading(&self.status);
                ui.add(ProgressBar::new(self.progress.unwrap_or_default()).show_percentage());
                ui.label("DBDrawer se reiniciará al terminar.");
            });
    }
    pub fn notice(&mut self, ctx: &Context) -> bool {
        if self.dismissed || self.release.is_none() {
            return false;
        }
        TopBottomPanel::top("available")
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(Icon::Download.text(17.).color(MINT));
                    ui.label(&self.status);
                    let open = ui.button("Ver actualización").clicked();
                    self.dismissed |= ui.button("Más tarde").clicked();
                    open
                })
                .inner
            })
            .inner
    }
    pub fn show(&mut self, ui: &mut Ui, changed: bool) -> bool {
        let mut install = false;
        surface().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("DBDrawer").font(semibold(19.)));
                badge(ui, CURRENT, MINT);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_enabled_ui(self.rx.is_none(), |ui| {
                        if secondary(ui, Icon::Refresh, "Buscar actualizaciones").clicked() {
                            self.search(ui.ctx())
                        }
                    });
                });
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                if self.rx.is_some() {
                    ui.spinner();
                }
                ui.colored_label(if self.error { DANGER } else { TEXT }, &self.status);
            });
            if let Some(r) = &self.release {
                ui.add_space(7.);
                field_label(ui, "Notas de la versión");
                ScrollArea::vertical().id_salt(&r.version).max_height(185.).show(ui, |ui| {
                    ui.add(
                        Label::new(if r.notes.trim().is_empty() { "Esta versión no incluye notas." } else { &r.notes })
                            .wrap()
                            .selectable(true),
                    );
                });
                ui.separator();
                ui.label(format!(
                    "Descarga de {:.1} MB · Se guardarán los ajustes y se reiniciará la aplicación.",
                    r.asset.size as f64 / 1e6
                ));
                if changed {
                    ui.colored_label(DANGER, "Guarda el proyecto antes de instalar.");
                }
                ui.add_enabled_ui(!changed, |ui| install = primary(ui, "Instalar y reiniciar").clicked());
            }
            if self.error {
                ui.hyperlink_to("Abrir GitHub Releases", format!("{SOURCE}/latest"));
            }
        });
        install
    }
    pub fn start_install(&mut self, ctx: &Context) {
        if let Some(release) = self.release.take() {
            self.progress = Some(0.);
            self.status = "Descargando y verificando…".into();
            self.worker(ctx, move |send| {
                install(release, send).map(|_| Event::Restart)
            });
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const NAME: &str = "DBDrawer-windows-x64.exe";
    fn manifest() -> Manifest {
        Manifest {
            version: "2.0.0".into(),
            tag: "release/v2.0.0".into(),
            notes: "Cambios".into(),
            files: [(NAME.into(), asset())].into(),
        }
    }
    fn asset() -> Asset {
        Asset {
            size: 3,
            sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
        }
    }
    #[test]
    fn failed_install_unlocks_and_keeps_error() {
        let ctx = Context::default();
        let (tx, rx) = channel();
        let mut u = Updates {
            rx: Some(rx),
            progress: Some(0.),
            ..Default::default()
        };
        tx.send(Event::Progress(0.5)).unwrap();
        u.poll(&ctx);
        assert!(u.busy());
        tx.send(Event::Failed("Cancelada".into())).unwrap();
        u.poll(&ctx);
        assert!(!u.busy() && u.failed());
        assert_eq!(u.status, "Cancelada");
    }
    #[test]
    fn newer_stable_release_only() {
        let r = select(manifest(), "2.0.0-dev.1", NAME).unwrap().unwrap();
        assert_eq!(r.url, format!("{SOURCE}/download/release%2Fv2.0.0/{NAME}"));
        assert_eq!(r.notes, "Cambios");
        assert!(select(manifest(), "2.0.0", NAME).unwrap().is_none());
        assert!(select(manifest(), "2.0.1", NAME).unwrap().is_none());
        assert!(select(manifest(), "1.0.0", "other").is_err());
        let mut m = manifest();
        m.tag = "v1.0.0".into();
        assert!(select(m, "1.0.0", NAME).is_err());
    }
    #[test]
    fn platforms_and_manifest() {
        assert_eq!(package("windows", "x86_64").unwrap(), NAME);
        assert_eq!(package("macos", "aarch64"), package("macos", "x86_64"));
        assert!(package("linux", "x86_64").unwrap().ends_with(".deb"));
        assert!(package("linux", "arm").is_err());
        assert!(PublicKey::from_base64(include_str!("../update.pub").trim()).is_ok());
        assert!(verify(br#"{"payload":"{}","signature":"false"}"#).is_err());
    }
    #[test]
    fn reject_incomplete_or_replaced_installers() {
        let mut out = Vec::new();
        copy_verified(&b"abc"[..], &mut out, &asset(), |_| {}).unwrap();
        assert_eq!(out, b"abc");
        for input in ["ab", "abcd", "abd"] {
            assert!(copy_verified(input.as_bytes(), std::io::sink(), &asset(), |_| {}).is_err());
        }
    }
}
