#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod canvas;
mod edit;
mod engines;
mod export;
mod icons;
mod import_sql;
mod model;
mod navigation;
mod settings;
mod storage;
mod titlebar;
mod toolbar;
mod updates;
mod welcome;
use canvas::Drag;
use edit::Panel;
use eframe::egui::{self, *};
use model::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};
use storage::*;

mod design;
mod diagram;
use design::*;
use icons::Icon;
fn tint(s: &str) -> Color32 {
    Color32::from_hex(s).unwrap_or(ACCENT)
}
fn main() -> eframe::Result {
    let icon =
        eframe::icon_data::from_png_bytes(include_bytes!("../assets/icons/128x128.png")).unwrap();
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_icon(icon.clone())
            .with_decorations(false)
            .with_inner_size([1440., 900.])
            .with_min_inner_size([900., 600.]),
        ..Default::default()
    };
    eframe::run_native(
        "DBDrawer",
        options,
        Box::new(move |cc| {
            let ctx = &cc.egui_ctx;
            let logo = ctx.load_texture(
                "DBDrawer",
                ColorImage::from_rgba_unmultiplied([128, 128], &icon.rgba),
                TextureOptions::LINEAR,
            );
            design::install(ctx);
            let mut app = Drawer::new(logo, Prefs::load());
            app.updates.search(ctx);
            if let Some(file) = std::env::args_os().nth(1) {
                if let Err(e) = app.open(file.into()) {
                    app.message = e
                }
            }
            Ok(Box::new(app))
        }),
    )
}

struct Drawer {
    updates: updates::Updates,
    logo: TextureHandle,
    logos: engines::Logos,
    welcome_filter: String,
    prefs: Prefs,
    home: bool,
    tabs: Vec<storage::Tab>,
    active: usize,
    directory: Option<PathBuf>,
    db: Project,
    folder: Option<PathBuf>,
    projects: Vec<PathBuf>,
    source: Option<(PathBuf, String)>,
    changed: bool,
    past: Vec<Project>,
    future: Vec<Project>,
    message: String,
    selected: HashSet<String>,
    panel: Option<Panel>,
    section: usize,
    filter: String,
    sidebar: bool,
    zoom: f32,
    pan: Vec2,
    drag: Option<Drag>,
    fit: bool,
    fit_selection: bool,
    transition: Option<canvas::ViewTransition>,
    hand: bool,
    exit: bool,
    show_code: bool,
}
impl Drawer {
    fn new(logo: TextureHandle, prefs: Prefs) -> Self {
        Self {
            updates: Default::default(),
            logo,
            logos: Default::default(),
            welcome_filter: String::new(),
            prefs,
            home: true,
            tabs: vec![],
            active: 0,
            directory: None,
            db: Project::default(),
            folder: None,
            projects: vec![],
            source: None,
            changed: false,
            past: vec![],
            future: vec![],
            message: String::new(),
            selected: HashSet::new(),
            panel: None,
            section: 0,
            filter: String::new(),
            sidebar: true,
            zoom: 1.,
            pan: Vec2::ZERO,
            drag: None,
            fit: true,
            fit_selection: false,
            transition: None,
            hand: false,
            exit: false,
            show_code: true,
        }
    }

    fn action(&mut self, i: usize) {
        match i {
            0 => {
                if let Err(e) = self.save(false) {
                    self.message = e
                }
            }
            1 => self.pick(),
            2 => self.edit_table(None),
            3 => self.link("", ""),
            4 => self.group(None),
            5 => {
                let old = self.db.clone();
                self.db.arrange();
                self.commit(old);
                self.fit = true
            }
            6 => self.fit = true,
            7 => self.sidebar = !self.sidebar,
            8 | 9 => self.history(i == 9),
            10 => self.panel = Some(Panel::Export(export::Export::default())),
            11 => self.panel = Some(Panel::New("mi_base".into(), self.prefs.engine.clone())),
            _ => {}
        }
    }
}
impl eframe::App for Drawer {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        let installing = self.updates.busy();
        self.updates.poll(ctx);
        if installing && self.updates.failed() {
            self.open_updates(ctx);
        }
        if self.updates.busy() {
            if ctx.input(|i| i.viewport().close_requested()) {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            }
            self.updates.blocking(ctx);
            return;
        }
        self.titlebar(ctx);
        if self.panel.is_none() && self.updates.notice(ctx) {
            self.open_updates(ctx);
        }
        if ctx.input(|i| i.viewport().close_requested()) && self.unsaved() && !self.exit {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.panel = Some(Panel::Exit(true));
        }
        if !self.home && self.panel.is_none() && !ctx.wants_keyboard_input() {
            for i in 0..SHORTCUTS.len() {
                let key = &self.prefs.keys[i];
                let (ctrl, name) = key
                    .strip_prefix("Ctrl+")
                    .map_or((false, key.as_str()), |k| (true, k));
                if let Some(k) = Key::from_name(name) {
                    if ctx.input_mut(|s| {
                        s.consume_key(
                            if ctrl {
                                Modifiers::COMMAND
                            } else {
                                Modifiers::NONE
                            },
                            k,
                        )
                    }) {
                        self.action(i);
                        break;
                    }
                }
            }
        }
        if !self.message.is_empty() && self.panel.is_none() {
            TopBottomPanel::top("notice").show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if button(ui, Icon::X, "Cerrar") {
                        self.message.clear()
                    }
                    ui.label(&self.message);
                    if let Some(p) = self.message.strip_prefix("Exportado · ") {
                        if ui.button("Abrir").clicked() {
                            let _ = open::that(p);
                        }
                        if ui.button("Carpeta").clicked() {
                            if let Some(folder) = Path::new(p).parent() {
                                let _ = open::that(folder);
                            }
                        }
                    }
                });
            });
        }
        if self.home {
            self.start(ctx)
        } else {
            self.sidebar(ctx);
            self.canvas(ctx);
        }
        self.dialog(ctx);
        titlebar::resize(ctx);
    }
}
mod sql_editor;
#[cfg(test)]
mod tests;
