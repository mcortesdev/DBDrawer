use super::*;

fn caption(ui: &Ui, rect: Rect, s: &str, font: FontId, color: Color32) {
    let mut job = text::LayoutJob::simple_singleline(s.into(), font, color);
    job.wrap.max_width = rect.width().max(1.);
    job.wrap.max_rows = 1;
    let galley = ui.fonts(|fonts| fonts.layout_job(job));
    ui.painter().galley(
        rect.left_center() - vec2(0., galley.size().y / 2.),
        galley,
        color,
    );
}

struct Entry<'a> {
    icon: Icon,
    color: Color32,
    title: &'a str,
    detail: &'a str,
    count: &'a str,
    selected: bool,
}
impl Entry<'_> {
    fn show(&self, ui: &mut Ui) -> (Response, bool) {
        let table = self.detail.is_empty();
        let (rect, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), if table { 45. } else { 58. }),
            Sense::hover(),
        );
        let mut target = rect;
        if table {
            target.max.x -= 33.;
        }
        let r = ui.interact(target, ui.next_auto_id().with("item"), Sense::click());
        let hot = r.hovered() || r.has_focus();
        let color = self.color;
        let p = ui.painter();
        let stroke = if self.selected {
            color
        } else if hot {
            MUTED
        } else {
            LINE
        };
        let bg = if self.selected {
            SURFACE.lerp_to_gamma(color, 0.12)
        } else if hot {
            RAISED
        } else {
            CARD
        };
        p.rect(rect, 9, bg, Stroke::new(1_f32, stroke), StrokeKind::Inside);
        let origin = rect.left_center();
        p.rect_filled(
            Rect::from_center_size(origin + vec2(2.5, 0.), vec2(3., rect.height() - 16.)),
            2,
            color,
        );
        self.icon.paint(ui, origin + vec2(22., 0.), 16., color);
        let end = rect.right() - if table { 34. } else { 10. };
        let width = if self.count.is_empty() {
            0.
        } else {
            let galley = p.layout_no_wrap(
                self.count.into(),
                semibold(11.),
                if table { MUTED } else { color },
            );
            let w = galley.size().x + 13.;
            let badge = Rect::from_center_size(pos2(end - w / 2., origin.y), vec2(w, 21.));
            p.rect_filled(
                badge,
                6,
                if table {
                    BG
                } else {
                    color.gamma_multiply(0.12)
                },
            );
            p.galley(badge.center() - galley.size() / 2., galley, TEXT);
            w + 7.
        };
        let mut label = rect;
        label.min.x += 39.;
        label.max.x = end - width;
        caption(
            ui,
            label.translate(vec2(0., if table { 0. } else { -10. })),
            self.title,
            semibold(13.),
            TEXT,
        );
        if !table {
            caption(
                ui,
                label.translate(vec2(0., 10.)),
                self.detail,
                FontId::proportional(11.5),
                MUTED,
            );
        }
        let edit = if table {
            let center = rect.right_center() - vec2(17., 0.);
            let b = ui.interact(
                Rect::from_center_size(center, vec2(30., 32.)),
                r.id.with("edit"),
                Sense::click(),
            );
            Icon::Ellipsis.paint(
                ui,
                center,
                16.,
                if b.hovered() || b.has_focus() {
                    TEXT
                } else {
                    MUTED
                },
            );
            b.on_hover_text("Editar tabla")
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked()
        } else {
            false
        };
        r.widget_info(|| {
            WidgetInfo::selected(WidgetType::SelectableLabel, true, self.selected, self.title)
        });
        let tip = if table {
            format!("{}   ·   {} columnas", self.title, self.count)
        } else {
            format!("{}\n{}", self.title, self.detail)
        };
        (
            r.on_hover_text(tip)
                .on_hover_cursor(CursorIcon::PointingHand),
            edit,
        )
    }
}

impl Drawer {
    pub fn sidebar(&mut self, ctx: &Context) {
        SidePanel::left("rail")
            .exact_width(74.)
            .resizable(false)
            .frame(Frame::new().fill(BG).inner_margin(6))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.spacing_mut().item_spacing.y =
                        if ui.available_height() < 635. { 2. } else { 6. };
                    for (label, icon, i) in [
                        ("Nuevo", Icon::Plus, 11),
                        ("Abrir", Icon::FolderOpen, 1),
                        ("Guardar", Icon::Save, 0),
                    ] {
                        if nav(ui, icon, label, false, &self.shortcut_tip(i)).clicked() {
                            self.action(i)
                        }
                    }
                    ui.separator();
                    for (i, (label, icon)) in [
                        ("Tablas", Icon::Table2),
                        ("Enlaces", Icon::Workflow),
                        ("Código", Icon::CodeXml),
                        ("Archivos", Icon::Layers),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let active = self.sidebar && self.section == i;
                        let tip = if active {
                            "Ocultar panel"
                        } else {
                            [
                                "Tablas",
                                "Relaciones",
                                "Programación",
                                "Archivos del proyecto",
                            ][i]
                        };
                        if nav(ui, icon, label, active, tip).clicked() {
                            if i != self.section {
                                self.filter.clear()
                            }
                            self.section = i;
                            self.sidebar = !active;
                            if i == 3 && !active {
                                self.refresh_files();
                            }
                        }
                    }
                    ui.separator();
                    if nav(
                        ui,
                        Icon::Download,
                        "Exportar",
                        false,
                        &self.shortcut_tip(10),
                    )
                    .clicked()
                    {
                        self.action(10)
                    }
                    ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                        if button(ui, Icon::CircleHelp, "Ayuda") {
                            self.panel = Some(Panel::Help)
                        }
                        if button(ui, Icon::Settings2, "Configuración") {
                            self.panel = Some(Panel::Prefs(self.prefs.clone()))
                        }
                    });
                });
            });
        if !self.sidebar {
            return;
        }
        SidePanel::left("details")
            .default_width(300.)
            .width_range(260. ..=420.)
            .frame(Frame::new().fill(SURFACE).inner_margin(13))
            .show(ctx, |ui| {
                self.project_header(ui);
                ui.add_space(7.);
                ui.separator();
                ui.add_space(4.);
                if self.section == 3 {
                    self.files_panel(ui);
                    return;
                }
                let counts = [
                    self.db.tables.len(),
                    self.db.refs.len(),
                    self.db.programs.len(),
                ];
                let title = ["Tablas", "Relaciones", "Programación"][self.section];
                ui.horizontal(|ui| {
                    ui.heading(title);
                    badge(ui, &counts[self.section].to_string(), ACCENT);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let tip = if self.section == 2 {
                            "Nueva rutina".into()
                        } else {
                            self.shortcut_tip(self.section + 2)
                        };
                        if ui
                            .add(
                                Button::new(Icon::Plus.text(18.).color(BG))
                                    .fill(ACCENT)
                                    .min_size(vec2(33., 31.)),
                            )
                            .on_hover_text(tip)
                            .clicked()
                        {
                            match self.section {
                                0 => self.action(2),
                                1 => self.action(3),
                                _ => self.program(None),
                            }
                        }
                    });
                });
                search(ui, &mut self.filter);
                if self.section == 2 {
                    ui.checkbox(&mut self.show_code, "Mostrar en el lienzo");
                }
                let filter = self.filter.trim().to_lowercase();
                ScrollArea::vertical()
                    .id_salt(("entries", self.section, &filter))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 6.;
                        let mut found = false;
                        match self.section {
                            0 => found = self.table_entries(ui, &filter),
                            1 => {
                                for link in &self.db.refs {
                                    if let (Some((a, c)), Some((b, d))) =
                                        (self.db.column(&link.from), self.db.column(&link.to))
                                    {
                                        let from = format!("{}.{}", a.name, c.name);
                                        let to = format!("{}.{}", b.name, d.name);
                                        if !format!("{from} → {to} · {}", link.kind)
                                            .to_lowercase()
                                            .contains(&filter)
                                        {
                                            continue;
                                        }
                                        found = true;
                                        let row = Entry {
                                            icon: Icon::Workflow,
                                            color: BLUE,
                                            title: &from,
                                            detail: &format!("→  {to}"),
                                            count: &link.kind,
                                            selected: false,
                                        };
                                        if row.show(ui).0.clicked() {
                                            self.panel = Some(Panel::Relation(link.clone()))
                                        }
                                    }
                                }
                            }
                            _ => {
                                for p in &self.db.programs {
                                    let (icon, color, kind) = p.visual();
                                    if !format!("{} {kind} {}", p.name, p.kind)
                                        .to_lowercase()
                                        .contains(&filter)
                                    {
                                        continue;
                                    }
                                    found = true;
                                    let row = Entry {
                                        icon,
                                        color: if p.enabled { color } else { MUTED },
                                        title: &p.name,
                                        detail: kind,
                                        count: if p.enabled { "" } else { "Inactiva" },
                                        selected: self.selected.contains(&p.id),
                                    };
                                    if row.show(ui).0.clicked() {
                                        self.panel = Some(Panel::Program(p.clone()))
                                    }
                                }
                            }
                        }
                        if !found {
                            ui.add_space(24.);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new(if !filter.is_empty() {
                                        "Sin coincidencias"
                                    } else {
                                        [
                                            "Aún no hay tablas",
                                            "Aún no hay relaciones",
                                            "Aún no hay rutinas",
                                        ][self.section]
                                    })
                                    .color(MUTED),
                                );
                                if !filter.is_empty() && ui.small_button("Limpiar filtro").clicked()
                                {
                                    self.filter.clear()
                                }
                            });
                        }
                    });
            });
    }
    fn files_panel(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Archivos").font(semibold(16.)));
            badge(ui, &self.projects.len().to_string(), ACCENT);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(ui, Icon::Refresh, "Actualizar lista") {
                    self.refresh_files();
                }
                if button(ui, Icon::FolderOpen, "Abrir otra carpeta") {
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        self.browse(path.clone());
                        if self.folder.as_ref() == Some(&path) {
                            self.directory = Some(path);
                            self.filter.clear();
                            self.refresh_files();
                        }
                    }
                }
            });
        });
        if let Some(dir) = self.project_dir() {
            ui.add(
                Label::new(
                    RichText::new(dir.display().to_string())
                        .small()
                        .color(MUTED),
                )
                .truncate(),
            )
            .on_hover_text(dir.display().to_string());
        } else {
            ui.weak("Abre una carpeta para ver sus diagramas.");
            return;
        }
        search(ui, &mut self.filter);
        let filter = self.filter.to_lowercase();
        let mut open = None;
        ScrollArea::vertical()
            .id_salt("project_files")
            .show(ui, |ui| {
                let mut found = false;
                for path in &self.projects {
                    let name = path.file_stem().unwrap_or_default().to_string_lossy();
                    if !name.to_lowercase().contains(&filter) {
                        continue;
                    }
                    found = true;
                    let selected = self.source.as_ref().is_some_and(|s| s.0 == *path);
                    let opened =
                        (0..self.tabs.len()).any(|i| self.tab_info(i).2 == Some(path.as_path()));
                    ui.horizontal(|ui| {
                        ui.label(
                            Icon::Database
                                .text(15.)
                                .color(if opened { MINT } else { MUTED }),
                        );
                        if ui
                            .add_sized(
                                [ui.available_width(), 31.],
                                Button::selectable(selected, name.as_ref()).truncate(),
                            )
                            .on_hover_text(path.display().to_string())
                            .clicked()
                        {
                            open = Some(path.clone());
                        }
                    });
                }
                if !found {
                    ui.weak(if filter.is_empty() {
                        "Esta carpeta no contiene diagramas."
                    } else {
                        "Sin coincidencias."
                    });
                }
            });
        if let Some(path) = open {
            if let Err(e) = self.open(path) {
                self.message = e;
            } else {
                self.section = 3;
                self.sidebar = true;
                self.refresh_files();
            }
        }
    }
    fn project_header(&mut self, ui: &mut Ui) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.), Sense::hover());
        if let Some(&engine) = ENGINES.iter().find(|&&e| e == self.db.engine) {
            self.logos
                .paint(ui, engine, rect.left_center() + vec2(21., 0.), 41.);
        }
        let mut title = rect;
        title.min.x += 53.;
        title.max.x -= 32.;
        caption(
            ui,
            title.translate(vec2(0., -10.)),
            &self.db.name,
            semibold(15.),
            TEXT,
        );
        caption(
            ui,
            title.translate(vec2(0., 11.)),
            &self.db.engine,
            FontId::proportional(12.),
            MUTED,
        );
        let r = ui.interact(rect, ui.id().with("rename"), Sense::click());
        Icon::Pencil.paint(
            ui,
            rect.right_center() - vec2(13., 0.),
            15.,
            if r.hovered() { ACCENT } else { MUTED },
        );
        if r.on_hover_text(format!("Renombrar {}", self.db.name))
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            self.panel = Some(Panel::Rename(self.db.name.clone()))
        }
        ui.horizontal(|ui| {
            let saved = !self.changed && self.source.is_some();
            let (dot, _) = ui.allocate_exact_size(vec2(9., 10.), Sense::hover());
            ui.painter()
                .circle_filled(dot.center(), 3.5, if saved { MINT } else { GOLD });
            ui.label(
                RichText::new(if saved { "Guardado" } else { "Sin guardar" })
                    .small()
                    .color(MUTED),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(ui, Icon::Copy, "Guardar copia") {
                    if let Err(e) = self.save(true) {
                        self.message = e
                    }
                }
            });
        });
    }
    fn table_entries(&mut self, ui: &mut Ui, filter: &str) -> bool {
        let mut edit = None;
        let mut group = None;
        let mut found = false;
        let membership: std::collections::HashMap<_, _> = self
            .db
            .groups
            .iter()
            .flat_map(|g| g.members.iter().map(move |id| (id, &g.id)))
            .collect();
        let focus = self.db.focus(&self.selected);
        let mut sections = std::collections::HashMap::new();
        for t in &self.db.tables {
            if t.name.to_lowercase().contains(filter) {
                sections
                    .entry(membership.get(&t.id).copied())
                    .or_insert_with(Vec::new)
                    .push(t);
            }
        }
        for g in self.db.groups.iter().map(Some).chain([None]) {
            let Some(tables) = sections.remove(&g.map(|g| &g.id)) else {
                continue;
            };
            found = true;
            let rows = |ui: &mut Ui| {
                for t in tables {
                    let selected = self.selected.contains(&t.id);
                    let related = !selected && focus.tables.contains(t.id.as_str());
                    let row = Entry {
                        icon: if related { Icon::Link } else { Icon::Table2 },
                        color: if selected {
                            ACCENT
                        } else if related {
                            MINT
                        } else {
                            tint(&t.color)
                        },
                        title: &t.name,
                        detail: "",
                        count: &t.cols.len().to_string(),
                        selected,
                    };
                    let (r, more) = row.show(ui);
                    if r.clicked() {
                        self.selected = HashSet::from([t.id.clone()]);
                        self.fit_selection = true;
                    }
                    if more || r.double_clicked() {
                        edit = Some(t.clone());
                    }
                }
            };
            if let Some(g) = g {
                let header = CollapsingHeader::new(RichText::new(&g.name).color(tint(&g.color)))
                    .id_salt(&g.id)
                    .default_open(true)
                    .open((!filter.is_empty()).then_some(true))
                    .show(ui, rows);
                if header.header_response.double_clicked()
                    || header.header_response.secondary_clicked()
                {
                    group = Some(g.clone())
                }
            } else {
                rows(ui)
            }
        }
        if let Some(t) = edit {
            self.edit_table(Some(t))
        }
        if let Some(g) = group {
            self.group(Some(g))
        }
        found
    }
}
