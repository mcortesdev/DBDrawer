use super::*;
use crate::model::Link;
#[derive(Clone)]
pub enum Panel {
    Import(Box<import_sql::Import>),
    New(String, String),
    Rename(String),
    Table(Table),
    Relation(Link),
    Group(Group),
    Program(Program),
    Prefs(Prefs),
    Export(export::Export),
    Help,
    Exit(bool),
}
fn choose(ui: &mut Ui, id: &str, value: &mut String, choices: &[&str]) {
    ComboBox::from_id_salt(id)
        .selected_text(value.as_str())
        .show_ui(ui, |ui| {
            for &s in choices {
                ui.selectable_value(value, s.to_string(), s);
            }
        });
}
fn colors(ui: &mut Ui, value: &mut String) {
    ui.horizontal(|ui| {
        for s in COLORS {
            if ui
                .add_sized(
                    [30., 27.],
                    Button::new(if s == value { "✓" } else { "" }).fill(tint(s)),
                )
                .clicked()
            {
                *value = s.into()
            }
        }
        let col = tint(value).to_array();
        let mut rgb = [col[0], col[1], col[2]];
        if ui.color_edit_button_srgb(&mut rgb).changed() {
            *value = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
        }
    });
}
fn table_ui(ui: &mut Ui, t: &mut Table, engine: &str) {
    ui.horizontal(|ui| {
        field_label(ui, "Nombre");
        ui.add(
            TextEdit::singleline(&mut t.name)
                .margin(Margin::symmetric(9, 7))
                .desired_width(ui.available_width() - 370.),
        );
        field_label(ui, "Color");
        colors(ui, &mut t.color);
    });
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(Icon::Table2.text(15.).color(ACCENT));
        ui.label(RichText::new("Columnas").font(semibold(14.)));
        badge(ui, &t.cols.len().to_string(), ACCENT);
    });
    let mut remove = None;
    let mut swap = None;
    Grid::new("cols")
        .striped(true)
        .spacing(vec2(12., 6.))
        .show(ui, |ui| {
            for h in ["Columna", "Tipo", "PK", "Única", "Obligatoria", "Orden", ""] {
                let width = match h {
                    "Columna" => 180.,
                    "Tipo" => 184.,
                    _ => 0.,
                };
                ui.add_sized(
                    [width, 25.],
                    Label::new(RichText::new(h).font(semibold(12.5)).color(MUTED))
                        .halign(Align::LEFT),
                );
            }
            ui.end_row();
            let len = t.cols.len();
            for (i, c) in t.cols.iter_mut().enumerate() {
                ui.add_sized([180., 29.], TextEdit::singleline(&mut c.name));
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [134., 29.],
                        TextEdit::singleline(&mut c.ty).font(TextStyle::Monospace),
                    );
                    ui.menu_button(Icon::ChevronDown.text(14.), |ui| {
                        ScrollArea::vertical().max_height(240.).show(ui, |ui| {
                            for ty in types(engine)
                                .split_whitespace()
                                .chain((engine == "MariaDB").then_some("uuid"))
                            {
                                if ui.selectable_label(c.ty == ty, ty).clicked() {
                                    c.ty = match ty {
                                        "varchar" => "varchar(255)",
                                        "decimal" => "decimal(10,2)",
                                        _ => ty,
                                    }
                                    .into();
                                    ui.close()
                                }
                            }
                        });
                    });
                });
                ui.checkbox(&mut c.pk, "").on_hover_text("Clave primaria");
                ui.checkbox(&mut c.unique, "").on_hover_text("UNIQUE");
                if c.pk {
                    c.required = true
                }
                ui.add_enabled(!c.pk, Checkbox::new(&mut c.required, ""));
                ui.horizontal(|ui| {
                    if button(ui, Icon::ArrowUp, "Subir") && i > 0 {
                        swap = Some((i, i - 1))
                    }
                    if button(ui, Icon::ArrowDown, "Bajar") && i + 1 < len {
                        swap = Some((i, i + 1))
                    }
                });
                if button(ui, Icon::Trash2, "Eliminar columna") {
                    remove = Some(i)
                }
                ui.end_row()
            }
        });
    if let Some(i) = remove {
        t.cols.remove(i);
    }
    if let Some((a, b)) = swap {
        t.cols.swap(a, b)
    }
    if secondary(ui, Icon::Plus, "Agregar columna").clicked() {
        t.cols.push(Column::new(
            "",
            if engine == "SQLite" {
                "text"
            } else {
                "varchar(255)"
            },
            false,
        ))
    }
    if matches!(engine, "MySQL" | "MariaDB") {
        ui.horizontal(|ui| {
            field_label(ui, "AUTO_INCREMENT");
            let mut selected = t
                .cols
                .iter()
                .find(|c| c.auto_increment)
                .map(|c| c.id.clone())
                .unwrap_or_default();
            ComboBox::from_id_salt("auto_increment")
                .selected_text(
                    t.cols
                        .iter()
                        .find(|c| c.auto_increment)
                        .map_or("Ninguna", |c| &c.name),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut selected, String::new(), "Ninguna");
                    for c in &t.cols {
                        ui.selectable_value(&mut selected, c.id.clone(), &c.name);
                    }
                });
            for c in &mut t.cols {
                c.auto_increment = c.id == selected;
                if c.auto_increment {
                    c.required = true;
                }
            }
        });
    }
    for i in t.indexes.iter().filter(|i| i.unique && i.columns.len() > 1) {
        let names = i
            .columns
            .iter()
            .filter_map(|id| t.cols.iter().find(|c| &c.id == id))
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>();
        if names.len() == i.columns.len() {
            ui.weak(format!("UNIQUE ({})", names.join(", ")));
        } else {
            ui.colored_label(
                GOLD,
                "Se eliminará la clave UNIQUE compuesta al quitar una de sus columnas.",
            );
        }
    }
}
fn relation_ui(ui: &mut Ui, db: &Project, r: &mut Link) {
    field_label(ui, "Cardinalidad");
    tabs(
        ui,
        &mut r.kind,
        &[
            (Icon::Workflow, "1:N", "Uno a muchos"),
            (Icon::Link, "1:1", "Uno a uno"),
            (Icon::Network, "N:M", "Muchos a muchos"),
        ],
    );
    for (label, id, only_key) in [
        (
            if r.kind == "N:M" {
                "Origen · clave primaria"
            } else {
                "Origen · clave foránea"
            },
            &mut r.from,
            r.kind == "N:M",
        ),
        (
            if r.kind == "N:M" {
                "Destino · clave primaria"
            } else {
                "Destino · clave primaria o única"
            },
            &mut r.to,
            true,
        ),
    ] {
        ui.add_space(4.);
        field_label(ui, label);
        let caption = |t: &Table, c: &Column| format!("{}.{}  ·  {}", t.name, c.name, c.ty);
        ComboBox::from_id_salt(label)
            .width(ui.available_width())
            .truncate()
            .selected_text(
                db.column(id)
                    .map(|(t, c)| caption(t, c))
                    .unwrap_or_else(|| "Selecciona una columna".into()),
            )
            .show_ui(ui, |ui| {
                for t in &db.tables {
                    for c in &t.cols {
                        if !only_key || t.simple(c) || (r.kind != "N:M" && c.unique) {
                            ui.selectable_value(id, c.id.clone(), caption(t, c));
                        }
                    }
                }
            });
    }
    if r.kind == "N:M" {
        ui.weak("Se creará una tabla intermedia con ambas claves.");
    }
    if !r.offset.is_empty() && ui.button("Restablecer recorrido").clicked() {
        r.offset.clear()
    }
}
fn program_ui(ui: &mut Ui, db: &Project, p: &mut Program) {
    if db.engine != "SQLite" {
        tabs(
            ui,
            &mut p.kind,
            &[
                (Icon::Braces, "procedure", "Procedimiento"),
                (Icon::Function, "function", "Función"),
                (Icon::Zap, "trigger", "Trigger"),
            ],
        );
    } else {
        badge(ui, "Trigger", GOLD);
    }
    ui.horizontal(|ui| {
        field_label(ui, "Nombre");
        ui.add(
            TextEdit::singleline(&mut p.name)
                .desired_width(ui.available_width() - 175.)
                .margin(Margin::symmetric(9, 7)),
        );
        ui.checkbox(&mut p.enabled, "Activar en SQL");
    });
    ui.add(
        TextEdit::singleline(&mut p.description)
            .hint_text("Descripción de la rutina")
            .margin(Margin::symmetric(9, 7))
            .desired_width(f32::INFINITY),
    );
    if p.kind == "trigger" {
        ui.horizontal(|ui| {
            ComboBox::from_id_salt("target")
                .selected_text(
                    db.tables
                        .iter()
                        .find(|t| t.id == p.table_id)
                        .map(|t| t.name.as_str())
                        .unwrap_or("Tabla"),
                )
                .show_ui(ui, |ui| {
                    for t in &db.tables {
                        ui.selectable_value(&mut p.table_id, t.id.clone(), &t.name);
                    }
                });
            choose(
                ui,
                "when",
                &mut p.timing,
                if db.engine == "SQL Server" {
                    &["AFTER", "INSTEAD OF"]
                } else {
                    &["AFTER", "BEFORE"]
                },
            );
            for evt in ["INSERT", "UPDATE", "DELETE"] {
                let mut checked = p.events.iter().any(|v| v == evt);
                if ui.checkbox(&mut checked, evt).changed() {
                    if checked {
                        if matches!(db.engine.as_str(), "MySQL" | "MariaDB" | "SQLite") {
                            p.events.clear()
                        }
                        p.events.push(evt.into())
                    } else {
                        p.events.retain(|v| v != evt)
                    }
                }
            }
        });
    } else {
        ui.horizontal(|ui| {
            ui.label("Parámetros");
            ui.text_edit_singleline(&mut p.parameters);
            if p.kind == "function" {
                ui.label("Devuelve");
                ui.add(TextEdit::singleline(&mut p.returns).desired_width(110.));
            }
        });
    }
    ui.horizontal(|ui| {
        ui.label(Icon::CodeXml.text(17.).color(ACCENT));
        ui.label(RichText::new("Editor SQL").font(semibold(14.)));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if button(ui, Icon::Copy, "Copiar SQL") {
                ui.ctx().copy_text(p.code.clone());
            }
            if ui
                .add_enabled(p.code.is_empty(), Button::new("Usar plantilla"))
                .clicked()
            {
                p.code = match p.kind.as_str() {
                    "function" => "BEGIN\n  RETURN 0;\nEND;",
                    "trigger" if matches!(db.engine.as_str(), "PostgreSQL" | "Supabase") => {
                        "BEGIN\n  RETURN NEW;\nEND;"
                    }
                    _ => "BEGIN\n  \nEND;",
                }
                .into()
            }
            ui.menu_button("Insertar campo", |ui| {
                for t in &db.tables {
                    ui.menu_button(&t.name, |ui| {
                        for c in &t.cols {
                            if ui.button(&c.name).clicked() {
                                p.code.push_str(&format!("{}.{}", t.name, c.name));
                                ui.close()
                            }
                        }
                    });
                }
            });
        });
    });
    sql_editor::editor(ui, db, p);
}
impl Drawer {
    pub fn edit_table(&mut self, t: Option<Table>) {
        let n = self.db.tables.len();
        self.panel = Some(Panel::Table(t.unwrap_or_else(|| Table {
            id: uid(),
            name: format!("tabla_{}", n + 1),
            x: self.db.tables.iter().map(|t| t.x + 340.).fold(0., f32::max),
            color: COLORS[n % 6].into(),
            cols: vec![Column::new(
                "id",
                if self.db.engine == "SQLite" {
                    "integer"
                } else {
                    "int"
                },
                true,
            )],
            ..Default::default()
        })))
    }
    pub fn group(&mut self, g: Option<Group>) {
        self.panel = Some(Panel::Group(g.unwrap_or_else(|| {
            Group {
                id: uid(),
                name: "Grupo".into(),
                members: self
                    .db
                    .tables
                    .iter()
                    .filter(|t| self.selected.contains(&t.id))
                    .map(|t| t.id.clone())
                    .collect(),
                color: COLORS[1].into(),
                ..Default::default()
            }
        })))
    }
    pub fn link(&mut self, from: &str, to: &str) {
        let key = |id: &str| self.db.column(id).is_some_and(|(t, c)| t.candidate(c));
        let (a, b) = if key(from) && !key(to) {
            (to, from)
        } else {
            (from, to)
        };
        self.panel = Some(Panel::Relation(Link {
            id: uid(),
            from: a.into(),
            to: b.into(),
            kind: if key(a) { "1:1" } else { "1:N" }.into(),
            ..Default::default()
        }))
    }
    pub fn program(&mut self, p: Option<Program>) {
        self.panel = Some(Panel::Program(p.unwrap_or_else(|| {
            Program {
                id: uid(),
                name: "rutina".into(),
                kind: if self.db.engine == "SQLite" {
                    "trigger"
                } else {
                    "procedure"
                }
                .into(),
                enabled: true,
                events: vec!["INSERT".into()],
                timing: "AFTER".into(),
                x: self.db.programs.len() as f32 * 340.,
                y: self
                    .db
                    .tables
                    .iter()
                    .map(|t| t.y + t.height() + 95.)
                    .fold(0., f32::max),
                ..Default::default()
            }
        })))
    }
    fn apply(&mut self, p: Panel, delete: bool, ctx: &Context) -> Result<bool, String> {
        let mut d = self.db.clone();
        match p {
            Panel::Import(input) => {
                self.load(input.finish()?, None);
                self.changed = true;
                self.sidebar = true;
                self.hand = false;
                return Ok(true);
            }
            Panel::New(name, engine) => {
                let db = Project::new(&name, &engine);
                db.validate()?;
                self.load(db, None);
                self.changed = true;
                return Ok(true);
            }
            Panel::Rename(n) => d.name = n,
            Panel::Relation(r) => {
                d.refs.retain(|a| a.id != r.id);
                if !delete {
                    if r.kind == "1:N" && d.column(&r.from).is_some_and(|(t, c)| t.candidate(c)) {
                        return Err("Usa 1:1 para una clave primaria simple o única o selecciona otra columna de origen.".into());
                    }
                    self.fit = r.kind == "N:M";
                    d.connect(r)?
                }
            }
            Panel::Table(t) => {
                let old = d.tables.iter().position(|a| a.id == t.id);
                if delete {
                    if d.programs
                        .iter()
                        .any(|p| p.kind == "trigger" && p.table_id == t.id)
                    {
                        return Err(
                            "Cambia o elimina los triggers asociados antes de eliminar la tabla."
                                .into(),
                        );
                    }
                    d.tables.retain(|a| a.id != t.id)
                } else if let Some(i) = old {
                    d.tables[i] = t
                } else {
                    d.tables.push(t);
                    self.fit = true
                }
                d.prune()
            }
            Panel::Group(g) => {
                d.groups.retain(|a| a.id != g.id);
                if !delete {
                    d.groups.push(g)
                }
            }
            Panel::Program(p) => {
                let old = d.programs.len();
                d.programs.retain(|a| a.id != p.id);
                if !delete {
                    self.fit = old == d.programs.len();
                    d.programs.push(p)
                }
            }
            Panel::Prefs(mut p) => {
                p.keys = settings::normalized(&p.keys)?;
                p.store()?;
                self.prefs = p;
                return Ok(true);
            }
            Panel::Export(e) => {
                if let Some(path) = e.save(&d, self.source.as_ref().map(|s| s.0.as_path()))? {
                    self.message = format!("Exportado · {}", path.display());
                    return Ok(true);
                }
                return Ok(false);
            }
            Panel::Help => return Ok(true),
            Panel::Exit(all) => {
                if all {
                    if !delete && !self.save_all()? {
                        return Ok(false);
                    }
                    self.exit = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                } else {
                    if !delete && !self.save(false)? {
                        return Ok(false);
                    }
                    self.close_tab();
                }
                return Ok(true);
            }
        }
        d.validate()?;
        let old = std::mem::replace(&mut self.db, d);
        self.commit(old);
        Ok(true)
    }
    pub fn dialog(&mut self, ctx: &Context) {
        let Some(mut panel) = self.panel.take() else {
            return;
        };
        let title = match &panel {
            Panel::Import(_) => "Importar SQL",
            Panel::New(..) => "Nuevo proyecto",
            Panel::Rename(_) => "Renombrar proyecto",
            Panel::Table(t) => {
                if self.db.tables.iter().any(|a| a.id == t.id) {
                    "Editar tabla"
                } else {
                    "Nueva tabla"
                }
            }
            Panel::Relation(r) => {
                if self.db.refs.iter().any(|a| a.id == r.id) {
                    "Editar relación"
                } else {
                    "Nueva relación"
                }
            }
            Panel::Program(p) => {
                if self.db.programs.iter().any(|a| a.id == p.id) {
                    "Editar rutina"
                } else {
                    "Nueva rutina"
                }
            }
            Panel::Group(g) => {
                if self.db.groups.iter().any(|a| a.id == g.id) {
                    "Editar grupo"
                } else {
                    "Nuevo grupo"
                }
            }
            Panel::Prefs(_) => "Configuración",
            Panel::Export(_) => "Exportar",
            Panel::Help => "Cómo usar el lienzo",
            Panel::Exit(_) => "Cambios sin guardar",
        };
        let mut close = false;
        let mut accept = false;
        let mut install = false;
        let mut delete = false;
        let m = Modal::new(Id::new(title)).frame(card()).show(ctx, |ui| {
            let width: f32 = match panel {
                Panel::Export(_) => 932.,
                Panel::Import(_) => 780.,
                Panel::Program(_) => 850.,
                Panel::Table(_) => 774.,
                Panel::Prefs(_) => 694.,
                Panel::New(..) => 612.,
                Panel::Relation(_) => 562.,
                _ => 510.,
            };
            ui.set_width(width.min(ctx.screen_rect().width() - 88.));
            close = modal_title(
                ui,
                match &panel {
                    Panel::New(..) => Icon::Database,
                    Panel::Import(_) => Icon::CodeXml,
                    Panel::Rename(_) => Icon::Pencil,
                    Panel::Table(_) => Icon::Table2,
                    Panel::Relation(_) => Icon::Workflow,
                    Panel::Program(_) => Icon::CodeXml,
                    Panel::Group(_) => Icon::Group,
                    Panel::Prefs(_) => Icon::Settings2,
                    Panel::Export(_) => Icon::Download,
                    Panel::Help => Icon::CircleHelp,
                    Panel::Exit(_) => Icon::TriangleAlert,
                },
                title,
                if matches!(panel, Panel::Program(_) | Panel::Table(_) | Panel::Relation(_) | Panel::Export(_)) {
                    &self.db.engine
                } else {
                    ""
                },
            );
            ui.add_space(6.);
            let mut can_delete = false;
            ScrollArea::vertical().max_height(ctx.screen_rect().height() - 240.).show(ui, |ui| match &mut panel {
                Panel::New(n, engine) => self.logos.picker(ui, n, engine),
                Panel::Import(input) => input.ui(ui),
                Panel::Rename(n) => {
                    field_label(ui, "Nombre del proyecto");
                    ui.add(TextEdit::singleline(n).desired_width(f32::INFINITY).margin(Margin::same(8)));
                }
                Panel::Table(t) => {
                    can_delete = self.db.tables.iter().any(|a| a.id == t.id);
                    table_ui(ui, t, &self.db.engine)
                }
                Panel::Relation(r) => {
                    can_delete = self.db.refs.iter().any(|a| a.id == r.id);
                    relation_ui(ui, &self.db, r)
                }
                Panel::Program(p) => {
                    can_delete = self.db.programs.iter().any(|a| a.id == p.id);
                    program_ui(ui, &self.db, p)
                }
                Panel::Group(g) => {
                    can_delete = self.db.groups.iter().any(|a| a.id == g.id);
                    field_label(ui, "Nombre del grupo");
                    ui.add(TextEdit::singleline(&mut g.name).desired_width(f32::INFINITY).margin(Margin::same(8)));
                    field_label(ui, "Color del grupo");
                    colors(ui, &mut g.color);
                    ui.separator();
                    field_label(ui, "Tablas del grupo");
                    for t in &self.db.tables {
                        let mut checked = g.members.contains(&t.id);
                        let used = self.db.groups.iter().any(|v| v.id != g.id && v.members.contains(&t.id));
                        if ui.add_enabled(!used, Checkbox::new(&mut checked, &t.name)).changed() {
                            if checked { g.members.push(t.id.clone()) } else { g.members.retain(|id| id != &t.id) }
                        }
                    }
                }
                Panel::Prefs(p) => {let dirty=self.unsaved();install=settings::show(ui,p,&mut self.logos,&mut self.updates,dirty)},
                Panel::Export(e) => e.ui(ui, &self.db),
                Panel::Help => {
                    ui.label("Arrastra el fondo para seleccionar varias tablas. Usa Mayús para añadir a la selección.");
                    ui.label("Arrastra los puntos de las columnas para crear vínculos.");
                    ui.label("Haz doble clic en una tarjeta o clic en una línea para editarla.");
                    ui.label("Rueda para desplazarte en vertical, Shift + rueda en horizontal y Ctrl + rueda para hacer zoom sobre el cursor.");
                    ui.label("Arrastra con el botón central para moverte libremente.");
                    ui.label("Haz clic en la marca para abrir los espacios de trabajo.");
                    ui.label("El ejemplo solo se guarda si eliges Guardar.");
                }
                Panel::Exit(all) => {
                    can_delete=true;
                    if *all {
                        ui.label("Hay cambios pendientes en estos diagramas");
                        for i in 0..self.tabs.len(){
                            let (db,dirty,_)=self.tab_info(i);
                            if dirty {ui.label(&db.name);}
                        }
                    }else{ui.label(format!("¿Guardar los cambios de {} antes de cerrar esta pestaña?",self.db.name));}
                }
            });
            if !self.message.is_empty() && !self.message.starts_with("Exportado · ") {
                ui.colored_label(DANGER, &self.message);
            }
            ui.separator();
            ui.horizontal(|ui| {
                if can_delete
                    && ui
                        .button(RichText::new(match panel {Panel::Exit(true)=>"Salir sin guardar", Panel::Exit(false)=>"Descartar",_=>"Eliminar"}).color(DANGER))
                        .clicked()
                {
                    delete = matches!(panel, Panel::Exit(_))
                        || rfd::MessageDialog::new()
                            .set_title("Confirmar eliminación")
                            .set_description("¿Eliminar este elemento del proyecto?")
                            .set_buttons(rfd::MessageButtons::YesNo)
                            .show()
                            == rfd::MessageDialogResult::Yes;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    accept = primary(
                        ui,
                        match panel {
                            Panel::Exit(true)=>"Guardar todo y salir",
 Panel::New(..) => "Crear proyecto",
                            Panel::Import(ref input) if !input.ready() => "Analizar SQL",
                            Panel::Import(_) => "Crear diagrama",
                            Panel::Export(_) => "Exportar",
                            Panel::Help => "Entendido",
                            _ => "Guardar",
                        },
                    )
                    .clicked();
                    if !matches!(panel, Panel::Help) {
                        close |= ui.button("Cancelar").clicked();
                    }
                });
            });
        });
        close |= m.should_close();
        if accept {
            if let Panel::Import(input) = &mut panel {
                if !input.ready() {
                    input.analyze();
                    accept = false;
                }
            }
        }
        if accept || delete || install {
            self.message.clear();
            match self.apply(panel.clone(), delete, ctx) {
                Ok(done) => {
                    close = done;
                    if done && install && !self.unsaved() {
                        self.updates.start_install(ctx);
                    }
                }
                Err(e) => {
                    self.message = e;
                    close = false
                }
            }
        }
        if !close {
            self.panel = Some(panel)
        } else if !self.message.starts_with("Exportado") && !self.changed {
            self.message.clear()
        }
    }
}
