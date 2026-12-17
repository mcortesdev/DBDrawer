use super::*;

// Pequeño esquema decorativo independiente de los datos del usuario.
fn illustration(p: &Painter, origin: Pos2) {
    for (a, b, color) in [
        (vec2(80., 47.), vec2(128., 28.), ACCENT),
        (vec2(80., 70.), vec2(153., 105.), MINT),
    ] {
        let x = origin.x + (a.x + b.x) * 0.5;
        let (a, b) = (origin + a, origin + b);
        p.add(Shape::line(
            vec![a, pos2(x, a.y), pos2(x, b.y), b],
            Stroke::new(1.6_f32, color),
        ));
        p.circle_filled(a, 3.5, color);
        p.circle_filled(b, 3.5, color);
    }
    for (offset, color, rows) in [
        (vec2(0., 22.), ACCENT, 4),
        (vec2(128., 0.), MINT, 3),
        (vec2(153., 78.), BLUE, 2),
    ] {
        let at = origin + offset;
        let rect = Rect::from_min_size(at, vec2(80., 24. + rows as f32 * 12.));
        p.rect(
            rect,
            7,
            CARD,
            Stroke::new(1_f32, color.gamma_multiply(0.72)),
            StrokeKind::Inside,
        );
        p.rect_filled(
            Rect::from_min_size(at + vec2(1., 1.), vec2(78., 17.)),
            6,
            color.gamma_multiply(0.18),
        );
        p.rect_filled(
            Rect::from_min_size(at + vec2(9., 8.), vec2(37., 4.)),
            2,
            color,
        );
        for j in 0..rows {
            let y = at.y + 26. + 12. * j as f32;
            p.circle_filled(pos2(at.x + 11., y), 2., if j == 0 { GOLD } else { MUTED });
            p.rect_filled(
                Rect::from_min_size(pos2(at.x + 19., y - 1.5), vec2([36., 25., 42., 32.][j], 3.)),
                2,
                MUTED.gamma_multiply(0.55),
            );
        }
    }
}

fn entry(ui: &mut Ui, path: &Path, folder: bool) -> (bool, bool) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 64.), Sense::hover());
    let mut target = rect;
    if folder {
        target.max.x -= 48.;
    }
    let r = ui
        .interact(target, ui.id().with(path), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let hover = r.hovered() || r.has_focus();
    let p = ui.painter();
    let color = if folder { ACCENT } else { MINT };
    p.rect(
        rect,
        10,
        if hover { RAISED } else { CARD },
        Stroke::new(1_f32, if hover { color } else { LINE }),
        StrokeKind::Inside,
    );
    let origin = rect.left_center();
    let at = origin + vec2(32., 0.);
    p.rect_filled(
        Rect::from_center_size(at, Vec2::splat(36.)),
        8,
        color.gamma_multiply(0.12),
    );
    (if folder {
        Icon::FolderOpen
    } else {
        Icon::Database
    })
    .paint(ui, at, 19., color);
    let name = if folder {
        path.file_name()
    } else {
        path.file_stem()
    }
    .unwrap_or(path.as_os_str())
    .to_string_lossy();
    let caption = path.display().to_string();
    let clipped = p.with_clip_rect(target.shrink2(vec2(34., 0.)).intersect(ui.clip_rect()));
    clipped.text(
        origin + vec2(64., -10.),
        Align2::LEFT_CENTER,
        &name,
        semibold(14.),
        TEXT,
    );
    clipped.text(
        origin + vec2(64., 11.),
        Align2::LEFT_CENTER,
        &caption,
        FontId::proportional(12.),
        MUTED,
    );
    Icon::ChevronRight.paint(
        ui,
        target.right_center() - vec2(18., 0.),
        16.,
        if hover { color } else { MUTED },
    );
    r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name.as_ref()));
    let open = r.on_hover_text(caption).clicked();
    let remove = if folder {
        let center = rect.right_center() - vec2(24., 0.);
        let close = ui.interact(
            Rect::from_center_size(center, Vec2::splat(31.)),
            ui.id().with(("forget", path)),
            Sense::click(),
        );
        let highlight = close.hovered() || close.has_focus();
        Icon::X.paint(ui, center, 15., if highlight { DANGER } else { MUTED });
        close.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, "Quitar de recientes"));
        close
            .on_hover_text("Quitar de recientes sin borrar la carpeta")
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
    } else {
        false
    };
    (open, remove)
}

impl Drawer {
    pub fn start(&mut self, ctx: &Context) {
        CentralPanel::default().frame(Frame::new().fill(BG)).show(ctx, |ui| {
            let screen = ui.max_rect();
            let painter = ui.painter();
            for x in (0..screen.width() as usize).step_by(24) {
                for y in (0..screen.height() as usize).step_by(24) {
                    painter.circle_filled(screen.min + vec2(x as f32, y as f32), 0.85, RAISED);
                }
            }
            let width = (screen.width() - 100.).min(884.);
            let height = (screen.height() - 70.).clamp(485., 605.);
            let rect = Rect::from_center_size(screen.center(), vec2(width, height));
            ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                card().inner_margin(26).show(ui, |ui| {
                    ui.set_width(width - 54.);
                    ui.horizontal(|ui| {
                        ui.image((self.logo.id(), Vec2::splat(36.)));
                        ui.label(RichText::new("DBDrawer").font(semibold(21.)));
                        ui.label(RichText::new(env!("CARGO_PKG_VERSION")).small().color(MUTED));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if button(ui, Icon::Settings2, "Configuración") {
                                self.panel = Some(Panel::Prefs(self.prefs.clone()))
                            }
                            if button(ui, Icon::Refresh, "Actualizaciones") {
                                self.open_updates(ui.ctx());
                            }
                            ui.separator();
                            badge(ui, "Modo local", MINT);
                        });
                    });
                    ui.add_space(9.);
                    let folders = self.folder.is_none();
                    let hero = Frame::new().fill(CARD).corner_radius(13).inner_margin(20).stroke(Stroke::new(1_f32, LINE));
                    hero.show(ui, |ui| {
                        ui.set_width(width - 96.);
                        let right = ui.max_rect().right_top();
                        if ui.available_width() > 635. {
                            illustration(ui.painter(), right + vec2(-240., -4.));
                        }
                        ui.set_min_height(118.);
                        ui.label(RichText::new(if folders { "Espacios de trabajo" } else { "Proyectos" }).font(semibold(25.)));
                        if let Some(path) = &self.folder {
                            ui.allocate_ui_with_layout(vec2(ui.available_width() - 260., 19.), Layout::top_down(Align::Min), |ui| {
                                ui.add(Label::new(RichText::new(path.display().to_string()).color(MUTED)).truncate())
                                    .on_hover_text(path.display().to_string());
                            });
                        } else {
                            ui.label(RichText::new("Abre una carpeta para organizar tus diagramas y proyectos.").color(MUTED));
                        }
                        ui.add_space(10.);
                        ui.horizontal(|ui| {
                            if primary(ui, "+  Nuevo proyecto").clicked() {
                                self.action(11)
                            }
                            if secondary(ui, Icon::FolderOpen, "Abrir carpeta").clicked() {
                                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                                    self.browse(path);
                                    self.welcome_filter.clear();
                                }
                            }
                            if secondary(ui, Icon::FileText, "Abrir proyecto").clicked() {
                                self.pick()
                            }
                        });
                    });
                    ui.add_space(6.);
                    let folders = self.folder.is_none();
                    let paths = if folders { &self.prefs.folders } else { &self.projects };
                    let count = paths.len();
                    let mut back = false;
                    let mut refresh = false;
                    ui.horizontal(|ui| {
                        if !folders {
                            back = button(ui, Icon::ArrowLeft, "Volver a espacios");
                        }
                        ui.label(RichText::new(if folders { "Carpetas recientes" } else { "Proyectos de la carpeta" }).font(semibold(15.)));
                        badge(ui, &count.to_string(), ACCENT);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if !folders {
                                refresh = button(ui, Icon::Refresh, "Actualizar lista");
                            }
                            if count > 3 || !self.welcome_filter.is_empty() {
                                ui.allocate_ui_with_layout(vec2(215., 36.), Layout::top_down(Align::Min), |ui| search(ui, &mut self.welcome_filter));
                            }
                        });
                    });
                    let filter = self.welcome_filter.trim().to_lowercase();
                    let mut action = None;
                    let list_height = (rect.bottom() - ui.cursor().top() - 97.).max(85.);
                    ScrollArea::vertical()
                        .id_salt(("recent", &self.folder, &filter))
                        .max_height(list_height)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let mut any = false;
                            for path in paths {
                                if !filter.is_empty() && !path.file_name().unwrap_or_default().to_string_lossy().to_lowercase().contains(&filter) {
                                    continue;
                                }
                                any = true;
                                let (open, remove) = entry(ui, path, folders);
                                if open || remove {
                                    action = Some((path.clone(), remove));
                                }
                            }
                            if !any {
                                ui.add_space(((list_height - 65.) / 2.).max(0.));
                                ui.vertical_centered(|ui| {
                                    ui.label(
                                        (if count > 0 {
                                            Icon::Search
                                        } else if folders {
                                            Icon::FolderOpen
                                        } else {
                                            Icon::Database
                                        })
                                        .text(23.)
                                        .color(ACCENT),
                                    );
                                    ui.label(
                                        RichText::new(if count > 0 {
                                            "No hay coincidencias."
                                        } else if folders {
                                            "Aquí aparecerán las carpetas que abras."
                                        } else {
                                            "Esta carpeta aún no tiene proyectos .dbdrawer."
                                        })
                                        .color(MUTED),
                                    );
                                });
                            }
                        });
                    if back {
                        self.folder = None;
                        self.welcome_filter.clear();
                    } else if refresh {
                        if let Some(dir) = self.folder.clone() {
                            self.browse(dir)
                        }
                    } else if let Some((path, remove)) = action {
                        if remove {
                            self.prefs.folders.retain(|f| f != &path);
                            if self.prefs.folders.is_empty() {
                                self.welcome_filter.clear();
                            }
                            self.message = self.prefs.store().err().unwrap_or_default();
                        } else if folders {
                            self.browse(path);
                            self.welcome_filter.clear();
                        } else if let Err(e) = self.open(path) {
                            self.message = e;
                        }
                    }
                    ui.separator();
                    ui.horizontal(|ui| {
                        if secondary(ui, Icon::Database, "Ver ejemplo").clicked() {
                            self.load(Project::parse(include_str!("../tienda_online.dbdrawer")).unwrap(), None)
                        }
                        ui.label(RichText::new("Tienda en línea   ·   PostgreSQL").color(MUTED).small());
                        if !self.db.name.is_empty() {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if secondary(ui, Icon::ArrowLeft, "Volver al editor").clicked() {
                                    self.switch_tab(self.active);
                                }
                            });
                        }
                    });
                });
            });
        });
    }
}
