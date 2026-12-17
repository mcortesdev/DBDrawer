use super::*;
use canvas::ShapeItem;
use std::fmt::Write as _;
#[derive(Clone)]
enum Preview {
    Text(String),
    Image(TextureHandle, Vec2),
}
#[derive(Clone)]
struct PreviewCache {
    key: (String, bool, HashSet<String>),
    content: Result<Preview, String>,
}
#[derive(Clone)]
pub struct Export {
    preview: Option<PreviewCache>,
    format: String,
    skip: HashSet<String>,
    page: String,
    landscape: bool,
    tile: bool,
    background: bool,
}
impl Default for Export {
    fn default() -> Self {
        Self {
            format: "SQL".into(),
            preview: None,
            skip: HashSet::new(),
            page: "A4".into(),
            landscape: true,
            tile: false,
            background: true,
        }
    }
}
impl Export {
    pub fn ui(&mut self, ui: &mut Ui, d: &Project) {
        tabs(
            ui,
            &mut self.format,
            &[
                (Icon::CodeXml, "SQL", "SQL"),
                (Icon::Image, "PNG", "PNG"),
                (Icon::Layers, "SVG", "SVG"),
                (Icon::Pdf, "PDF", "PDF"),
                (Icon::Json, "JSON", "JSON"),
            ],
        );
        let graphic = matches!(self.format.as_str(), "PDF" | "SVG" | "PNG");
        if graphic {
            ui.horizontal_wrapped(|ui| {
                if self.format == "PDF" {
                    ComboBox::from_id_salt("page")
                        .width(85.)
                        .selected_text(&self.page)
                        .show_ui(ui, |ui| {
                            for page in ["A3", "A4", "Carta", "Oficio"] {
                                ui.selectable_value(&mut self.page, page.into(), page);
                            }
                        });
                    ComboBox::from_id_salt("orientation")
                        .width(123.)
                        .selected_text(if self.landscape {
                            "Horizontal"
                        } else {
                            "Vertical"
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.landscape, true, "Horizontal");
                            ui.selectable_value(&mut self.landscape, false, "Vertical");
                        });
                    ComboBox::from_id_salt("tiling")
                        .width(146.)
                        .selected_text(if self.tile {
                            "Varias páginas"
                        } else {
                            "Una página"
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.tile, false, "Una página");
                            ui.selectable_value(&mut self.tile, true, "Varias páginas");
                        });
                }
                ui.checkbox(&mut self.background, "Fondo oscuro");
            });
        }
        let height = (ui.ctx().screen_rect().height() - 382.).clamp(204., 417.);
        let width = ui.available_width();
        ui.horizontal_top(|ui| {
            let side = (width * 0.35).clamp(256., 310.);
            ui.vertical(|ui| {
                surface().show(ui, |ui| {
                    ui.set_width(side - 30.);
                    ui.set_min_height(height);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Contenido").font(semibold(14.)));
                        if self.format != "JSON" {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button("Nada").clicked() {
                                    self.skip = d
                                        .tables
                                        .iter()
                                        .map(|t| &t.id)
                                        .chain(d.groups.iter().map(|g| &g.id))
                                        .chain(d.programs.iter().map(|p| &p.id))
                                        .cloned()
                                        .collect()
                                }
                                if ui.small_button("Todo").clicked() {
                                    self.skip.clear()
                                }
                            });
                        }
                    });
                    ui.separator();
                    if self.format == "JSON" {
                        ui.label("El archivo JSON incluye el proyecto completo.");
                        for (kind, n) in [
                            ("Tablas", d.tables.len()),
                            ("Relaciones", d.refs.len()),
                            ("Grupos", d.groups.len()),
                            ("Rutinas", d.programs.len()),
                        ] {
                            ui.horizontal(|ui| {
                                badge(ui, &n.to_string(), ACCENT);
                                ui.label(kind);
                            });
                        }
                    } else {
                        ScrollArea::vertical()
                            .id_salt("export_items")
                            .max_height(height - 56.)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 3.;
                                ui.spacing_mut().interact_size.y = 22.;
                                ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
                                self.section(
                                    ui,
                                    "Tablas",
                                    d.tables
                                        .iter()
                                        .map(|t| (&t.id, &t.name, Icon::Table2, tint(&t.color))),
                                );
                                self.section(
                                    ui,
                                    "Programación",
                                    d.programs.iter().map(|p| {
                                        let (icon, c, _) = p.visual();
                                        (&p.id, &p.name, icon, c)
                                    }),
                                );
                                if graphic {
                                    self.section(
                                        ui,
                                        "Grupos",
                                        d.groups.iter().map(|g| {
                                            (&g.id, &g.name, Icon::Layers, tint(&g.color))
                                        }),
                                    )
                                }
                            });
                    }
                });
            });
            let key = (self.format.clone(), self.background, self.skip.clone());
            if self.preview.as_ref().is_none_or(|cache| cache.key != key) {
                let content = self.render_preview(ui.ctx(), d);
                self.preview = Some(PreviewCache { key, content });
            }
            let content = &self.preview.as_ref().unwrap().content;
            ui.vertical(|ui| {
                surface().show(ui, |ui| {
                    ui.set_width(width - side - 38.);
                    ui.set_min_height(height);
                    ui.horizontal(|ui| {
                        ui.label(Icon::Eye.text(16.).color(ACCENT));
                        ui.label(RichText::new("Vista previa").font(semibold(14.)));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if let Ok(Preview::Text(text)) = content {
                                if button(ui, Icon::Copy, "Copiar contenido") {
                                    ui.ctx().copy_text(text.clone())
                                }
                            }
                            badge(ui, &d.engine, MINT);
                        });
                    });
                    ui.separator();
                    let available = vec2(ui.available_width(), height - 56.);
                    match content {
                        Err(err) => {
                            ui.colored_label(DANGER, err);
                        }
                        Ok(Preview::Text(text)) => {
                            ScrollArea::both()
                                .id_salt(("preview", &self.format))
                                .max_height(available.y)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.add(
                                        Label::new(sql_editor::colored(text, d))
                                            .extend()
                                            .selectable(true),
                                    );
                                });
                        }
                        Ok(Preview::Image(texture, size)) => {
                            let (area, _) = ui.allocate_exact_size(available, Sense::hover());
                            let p = ui.painter();
                            p.rect_filled(area, 7, BG);
                            if self.format == "PDF" {
                                let (w, h, scale, nx, ny) = self.layout(size.x, size.y);
                                if nx as i64 * ny as i64 > 500 {
                                    ui.colored_label(DANGER, "El mosaico supera las 500 páginas.");
                                    return;
                                }
                                let space = area.shrink(10.);
                                let z = (space.width() / (w * nx as f32))
                                    .min((space.height() - 22.) / (h * ny as f32));
                                let start = space.center()
                                    - vec2(w * nx as f32 * z, h * ny as f32 * z + 22.) * 0.5;
                                let printable = vec2(w - 48., h - 48.);
                                let canvas = printable * vec2(nx as f32, ny as f32);
                                for y in 0..ny {
                                    for x in 0..nx {
                                        let cell = vec2(x as f32, y as f32);
                                        let page = Rect::from_min_size(
                                            start + cell * vec2(w, h) * z,
                                            vec2(w, h) * z,
                                        );
                                        p.rect_filled(page.shrink(1.), 1, Color32::WHITE);
                                        let center = page.min
                                            + (Vec2::splat(24.) + canvas / 2. - cell * printable)
                                                * z;
                                        p.with_clip_rect(page.shrink(24. * z)).image(
                                            texture.id(),
                                            Rect::from_center_size(center, *size * scale * z),
                                            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                                            Color32::WHITE,
                                        );
                                    }
                                }
                                p.text(
                                    space.center_bottom(),
                                    Align2::CENTER_BOTTOM,
                                    format!(
                                        "{}  ·  {} {}",
                                        self.page,
                                        nx * ny,
                                        if nx * ny == 1 { "página" } else { "páginas" }
                                    ),
                                    semibold(12.),
                                    MUTED,
                                );
                            } else {
                                let box_size = area.size() - Vec2::splat(16.);
                                let scale = (box_size.x / size.x).min(box_size.y / size.y);
                                p.image(
                                    texture.id(),
                                    Rect::from_center_size(area.center(), *size * scale),
                                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                                    Color32::WHITE,
                                );
                            }
                        }
                    }
                });
            });
        });
    }
    fn section<'a>(
        &mut self,
        ui: &mut Ui,
        label: &str,
        rows: impl Iterator<Item = (&'a String, &'a String, Icon, Color32)>,
    ) {
        let rows: Vec<_> = rows.collect();
        if rows.is_empty() {
            return;
        }
        let n = rows
            .iter()
            .filter(|(id, ..)| !self.skip.contains(*id))
            .count();
        let mut all = n == rows.len();
        ui.horizontal(|ui| {
            if ui
                .add(
                    Checkbox::new(&mut all, RichText::new(label).font(semibold(13.)))
                        .indeterminate(n > 0 && n < rows.len()),
                )
                .changed()
            {
                for (id, ..) in &rows {
                    if all {
                        self.skip.remove(*id);
                    } else {
                        self.skip.insert((*id).clone());
                    }
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                field_label(ui, &format!("{n} / {}", rows.len()))
            });
        });
        for (id, name, icon, c) in rows {
            let mut on = !self.skip.contains(id);
            ui.horizontal(|ui| {
                ui.add_space(12.);
                ui.label(icon.text(14.).color(c));
                if ui.checkbox(&mut on, name).changed() {
                    if on {
                        self.skip.remove(id);
                    } else {
                        self.skip.insert(id.clone());
                    }
                }
            });
        }
        ui.separator();
    }
    fn render_preview(&self, ctx: &Context, db: &Project) -> Result<Preview, String> {
        if matches!(self.format.as_str(), "JSON" | "SQL") {
            return String::from_utf8(self.bytes(db)?)
                .map(Preview::Text)
                .map_err(err);
        }
        let svg = diagram(&self.selected(db)?, self.background);
        let mut opts = resvg::usvg::Options::default();
        for font in [INTER, SEMIBOLD, MONO] {
            opts.fontdb_mut().load_font_data(font.to_vec());
        }
        let tree = resvg::usvg::Tree::from_str(&svg, &opts).map_err(err)?;
        let size = vec2(tree.size().width(), tree.size().height());
        let scale = 1100. / size.max_elem();
        let mut map = resvg::tiny_skia::Pixmap::new(
            (size.x * scale).ceil() as u32,
            (size.y * scale).ceil() as u32,
        )
        .ok_or("No se pudo mostrar el diagrama")?;
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_scale(scale, scale),
            &mut map.as_mut(),
        );
        let image = ColorImage::from_rgba_premultiplied(
            [map.width() as usize, map.height() as usize],
            map.data(),
        );
        Ok(Preview::Image(
            ctx.load_texture("preview", image, TextureOptions::LINEAR),
            size,
        ))
    }
    fn selected(&self, db: &Project) -> Result<Project, String> {
        let mut d = db.clone();
        d.tables.retain(|t| !self.skip.contains(&t.id));
        d.programs.retain(|p| !self.skip.contains(&p.id));
        d.groups.retain(|g| !self.skip.contains(&g.id));
        d.prune();
        if d.tables.is_empty() && d.programs.is_empty() {
            return Err("Selecciona al menos un elemento".into());
        }
        Ok(d)
    }
    fn layout(&self, a: f32, b: f32) -> (f32, f32, f32, i32, i32) {
        let (mut w, mut h) = match self.page.as_str() {
            "A3" => (842., 1191.),
            "Carta" => (612., 792.),
            "Oficio" => (612., 1008.),
            _ => (595., 842.),
        };
        if self.landscape {
            std::mem::swap(&mut w, &mut h)
        }
        let (pw, ph) = (w - 48., h - 48.);

        let scale = if self.tile {
            0.75
        } else {
            (pw / a).min(ph / b)
        };
        let (nx, ny) = if self.tile {
            (
                (a * scale / pw).ceil() as i32,
                (b * scale / ph).ceil() as i32,
            )
        } else {
            (1, 1)
        };
        (w, h, scale, nx, ny)
    }
    fn bytes(&self, db: &Project) -> Result<Vec<u8>, String> {
        if self.format == "JSON" {
            return serde_json::to_vec_pretty(db).map_err(err);
        }
        let d = self.selected(db)?;
        if self.format == "SQL" {
            return Ok(sql(&d).into_bytes());
        }
        let svg = diagram(&d, self.background);
        if self.format == "SVG" {
            return Ok(svg.into_bytes());
        }
        let mut opts = resvg::usvg::Options::default();
        for font in [INTER, SEMIBOLD, MONO] {
            opts.fontdb_mut().load_font_data(font.to_vec());
        }
        opts.fontdb_mut().load_system_fonts();
        let tree = resvg::usvg::Tree::from_str(&svg, &opts).map_err(err)?;
        let size = tree.size().to_int_size();
        if self.format == "PDF" {
            return self.pdf(&tree);
        }
        if size.width() as u64 * size.height() as u64 > 50000000 {
            return Err("Imagen demasiado grande. Usa SVG o PDF.".into());
        }
        let mut pixels = resvg::tiny_skia::Pixmap::new(size.width(), size.height())
            .ok_or("Dimensiones inválidas")?;
        resvg::render(&tree, Default::default(), &mut pixels.as_mut());
        pixels.encode_png().map_err(err)
    }
    fn pdf(&self, tree: &resvg::usvg::Tree) -> Result<Vec<u8>, String> {
        use pdf_writer::{Content, Name, Pdf, Ref};
        let (a, b) = (tree.size().width(), tree.size().height());
        let (w, h, scale, nx, ny) = self.layout(a, b);
        let (pw, ph) = (w - 48., h - 48.);
        if nx as i64 * ny as i64 > 500 {
            return Err("El mosaico supera las 500 páginas.".into());
        }
        let mut pdf = Pdf::new();
        let mut next = Ref::new(1);
        let catalog = next.bump();
        let parent = next.bump();
        let (chunk, id) = svg2pdf::to_chunk(tree, Default::default()).map_err(err)?;
        let mut ids = std::collections::HashMap::new();
        let renumbered = chunk.renumber(|id| *ids.entry(id).or_insert_with(|| next.bump()));
        pdf.extend(&renumbered);
        let graphic = ids[&id];
        let symbol = Name(b"Diagram");
        let mut pages = vec![];
        pdf.catalog(catalog).pages(parent);
        for y in 0..ny {
            for x in 0..nx {
                let page = next.bump();
                let data = next.bump();
                pages.push(page);
                let dx = 24. + (pw * nx as f32 - a * scale) / 2. - pw * x as f32;
                let dy = 24. + (ph * ny as f32 - b * scale) / 2. - ph * (ny - y - 1) as f32;
                let mut c = Content::new();
                c.rect(24., 24., pw, ph).clip_nonzero().end_path();
                c.transform([a * scale, 0., 0., b * scale, dx, dy]);
                c.x_object(symbol);
                pdf.stream(data, &c.finish());
                let mut p = pdf.page(page);
                p.parent(parent)
                    .contents(data)
                    .media_box(pdf_writer::Rect::new(0., 0., w, h));
                p.resources().x_objects().pair(symbol, graphic);
            }
        }
        pdf.pages(parent).count(nx * ny).kids(pages);
        Ok(pdf.finish())
    }
    pub fn save(&self, db: &Project, path: Option<&Path>) -> Result<Option<PathBuf>, String> {
        let ext = self.format.to_lowercase();
        let mut save = rfd::FileDialog::new()
            .add_filter(&self.format, &[&ext])
            .set_file_name(format!("{}.{}", db.name, ext));
        if let Some(base) = path.and_then(Path::parent) {
            let dir = base.join("export");
            fs::create_dir_all(&dir).map_err(err)?;
            save = save.set_directory(dir)
        }
        let Some(mut p) = save.save_file() else {
            return Ok(None);
        };
        if p.extension().is_none() {
            p.set_extension(&ext);
        }
        if !p.extension().is_some_and(|s| s.eq_ignore_ascii_case(&ext)) {
            return Err(format!("Usa la extensión .{ext}"));
        }
        let old = if p.exists() {
            Some(fs::read(&p).map_err(err)?)
        } else {
            None
        };
        write(&p, &self.bytes(db)?, old.as_deref())?;
        Ok(Some(p))
    }
}
fn hex(c: Color32) -> String {
    let [r, g, b, _] = c.to_srgba_unmultiplied();
    format!("#{r:02x}{g:02x}{b:02x}")
}
// Los iconos se guardan como vectores para que el visor no necesite Lucide.
#[derive(Default)]
struct Outline(String);
impl ttf_parser::OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        let _ = write!(self.0, "M{x} {y}");
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let _ = write!(self.0, "L{x} {y}");
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        let _ = write!(self.0, "Q{a} {b} {x} {y}");
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        let _ = write!(self.0, "C{a} {b} {c} {d} {x} {y}");
    }
    fn close(&mut self) {
        self.0.push('Z');
    }
}
fn line(out: &mut String, points: &[Pos2], color: Color32, width: f32, dashed: bool) {
    let dash = if dashed {
        " stroke-dasharray='6 4'"
    } else {
        ""
    };
    let _ = write!(
        out,
        "<polyline fill='none' stroke='{}' stroke-opacity='{}' stroke-linejoin='round' stroke-width='{width}'{dash} points='",
        hex(color),
        color.a() as f32 / 255.
    );
    for p in points {
        let _ = write!(out, "{},{} ", p.x, p.y);
    }
    out.push_str("'/>");
}
fn diagram(db: &Project, bg: bool) -> String {
    let scene = db.scene(true, true);
    let area = scene.bounds.expand(32.);
    let mut out = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='{}' height='{}' viewBox='{} {} {} {}'>",
        area.width().ceil(),
        area.height().ceil(),
        area.left(),
        area.top(),
        area.width(),
        area.height()
    );
    if bg {
        let _ = write!(
            out,
            "<rect x='{}' y='{}' width='100%' height='100%' fill='{}'/>",
            area.left(),
            area.top(),
            hex(BG)
        );
    }
    let icons = ttf_parser::Face::parse(Icon::BYTES, 0).unwrap();
    for item in scene.items {
        match item {
            ShapeItem::Rect(r, rad, c, b) => {
                let _ = write!(
                    out,
                    "<rect x='{}' y='{}' width='{}' height='{}' rx='{rad}' fill='{}' fill-opacity='{}' stroke='{}' stroke-opacity='{}'/>",
                    r.left(),
                    r.top(),
                    r.width(),
                    r.height(),
                    hex(c),
                    c.a() as f32 / 255.,
                    hex(b),
                    b.a() as f32 / 255.
                );
            }
            ShapeItem::Text(p, s, size, c, face) => {
                let (family, weight) = match face {
                    canvas::Face::Body => ("Inter, Arial, sans-serif", 400),
                    canvas::Face::Heading => ("Inter, Arial, sans-serif", 600),
                    canvas::Face::Type => ("JetBrains Mono, monospace", 400),
                };
                let s = s
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;");
                let _ = write!(
                    out,
                    "<text x='{}' y='{}' font-size='{size}' font-family='{family}' font-weight='{weight}' fill='{}'>{s}</text>",
                    p.x,
                    p.y + size * 0.35,
                    hex(c)
                );
            }
            ShapeItem::Glyph(at, icon, size, color) => {
                let mut path = Outline::default();
                if let Some(bounds) = icons
                    .glyph_index(icon.glyph())
                    .and_then(|id| icons.outline_glyph(id, &mut path))
                {
                    let scale = size / icons.units_per_em() as f32;
                    let x = (bounds.x_min as f32 + bounds.x_max as f32) * 0.5;
                    let y = (bounds.y_min as f32 + bounds.y_max as f32) * 0.5;
                    let _ = write!(
                        out,
                        "<path fill='{}' transform='translate({} {}) scale({scale} -{scale}) translate({} {})' d='{}'/>",
                        hex(color),
                        at.x,
                        at.y,
                        -x,
                        -y,
                        path.0
                    );
                }
            }
            ShapeItem::Path(points, c) => line(&mut out, &points, c, 1., false),
            ShapeItem::Dependency(points, c) => line(&mut out, &points, c, 1.65, true),
            ShapeItem::Relation(index, c) => {
                let (id, points) = &scene.routes[index];
                line(&mut out, points, c, 1.8, false);
                for (p, text) in canvas::markers(points, &db.refs[*id].kind) {
                    let _ = write!(
                        out,
                        "<circle cx='{}' cy='{}' r='9' fill='{}' stroke='{}' stroke-width='1.25'/><text x='{}' y='{}' text-anchor='middle' font-size='11' font-weight='600' font-family='Inter, Arial, sans-serif' fill='{}'>{text}</text>",
                        p.x,
                        p.y,
                        hex(SURFACE),
                        hex(c),
                        p.x,
                        p.y + 4.,
                        hex(c)
                    );
                }
            }
        }
    }
    out.push_str("</svg>");
    out
}
fn sql(d: &Project) -> String {
    let mysql = matches!(d.engine.as_str(), "MariaDB" | "MySQL");
    let pg = matches!(d.engine.as_str(), "PostgreSQL" | "Supabase");
    let ms = d.engine == "SQL Server";
    let lite = d.engine == "SQLite";
    let quote = |s: &str| {
        if mysql {
            format!("{}{}{}", 96 as char, s, 96 as char)
        } else if ms {
            format!("[{s}]")
        } else {
            format!("\"{s}\"")
        }
    };
    let mut out = String::new();
    let mut foreign = vec![];
    for t in &d.tables {
        let name = quote(&t.name);
        let mut fields = vec![];
        let mut keys = vec![];
        for c in &t.cols {
            let col = quote(&c.name);
            if c.pk {
                keys.push(col.clone())
            }
            let unique = (c.unique || d.refs.iter().any(|r| r.from == c.id && r.kind == "1:1"))
                && !t
                    .indexes
                    .iter()
                    .any(|i| i.unique && i.columns.len() == 1 && i.columns[0] == c.id);
            fields.push(format!(
                "{col} {}{}{}{}",
                c.ty,
                if c.required || c.pk { " NOT NULL" } else { "" },
                if mysql && c.auto_increment {
                    " AUTO_INCREMENT"
                } else {
                    ""
                },
                if unique { " UNIQUE" } else { "" }
            ));
        }
        if !keys.is_empty() {
            let using = t
                .storage
                .primary_method
                .as_ref()
                .filter(|_| mysql)
                .map(|m| format!(" USING {m}"))
                .unwrap_or_default();
            fields.push(format!("PRIMARY KEY ({}){using}", keys.join(", ")))
        }
        for idx in &t.indexes {
            if !mysql && !idx.unique {
                continue;
            }
            let columns = idx
                .columns
                .iter()
                .filter_map(|id| t.cols.iter().find(|c| &c.id == id))
                .map(|c| quote(&c.name))
                .collect::<Vec<_>>();
            if columns.len() != idx.columns.len() {
                continue;
            }
            let name = idx.name.as_deref().map(|n| {
                quote(&if mysql {
                    n.replace('`', "``")
                } else if ms {
                    n.replace(']', "]]")
                } else {
                    n.replace('"', "\"\"")
                })
            });
            let prefix = if mysql {
                let key = if idx.unique { "UNIQUE KEY" } else { "KEY" };
                let method = idx
                    .method
                    .as_ref()
                    .map(|m| format!(" USING {m}"))
                    .unwrap_or_default();
                format!(
                    "{key}{}{method}",
                    name.map(|n| format!(" {n}")).unwrap_or_default()
                )
            } else {
                name.map(|n| format!("CONSTRAINT {n} UNIQUE"))
                    .unwrap_or("UNIQUE".into())
            };
            fields.push(format!("{prefix} ({})", columns.join(", ")));
        }
        for r in &d.refs {
            if let Some(c) = t.cols.iter().find(|c| c.id == r.from) {
                if let Some((b, target)) = d.column(&r.to) {
                    let fk = format!(
                        "FOREIGN KEY ({}) REFERENCES {} ({})",
                        quote(&c.name),
                        quote(&b.name),
                        quote(&target.name)
                    );
                    if lite {
                        fields.push(fk)
                    } else {
                        foreign.push(format!("ALTER TABLE {name} ADD {fk};"))
                    }
                }
            }
        }
        let mut options = String::new();
        if mysql {
            let o = &t.storage;
            for (key, value) in [
                ("ENGINE", &o.engine),
                ("DEFAULT CHARSET", &o.charset),
                ("COLLATE", &o.collation),
                ("ROW_FORMAT", &o.row_format),
            ] {
                if let Some(value) = value {
                    let _ = write!(options, " {key}={value}");
                }
            }
            if let Some(next) = o.next_id {
                let _ = write!(options, " AUTO_INCREMENT={next}");
            }
        }
        let _ = writeln!(
            out,
            "CREATE TABLE {name} (\n  {}\n){options};\n",
            fields.join(",\n  ")
        );
    }
    out.push_str(&foreign.join("\n"));
    let mut delimiter = "$$".to_string();
    while d.programs.iter().any(|p| p.code.contains(&delimiter)) {
        delimiter.push('$')
    }
    let mut routines: Vec<_> = d
        .programs
        .iter()
        .filter(|p| p.enabled && !p.code.trim().is_empty())
        .collect();
    routines.sort_by_key(|p| match p.kind.as_str() {
        "function" => 0,
        "procedure" => 1,
        _ => 2,
    });
    if mysql && !routines.is_empty() {
        let _ = writeln!(out, "\nDELIMITER {delimiter}");
    }
    if ms && !routines.is_empty() {
        out.push_str("\nGO\n")
    }
    for p in &routines {
        let name = quote(&p.name);
        let mut body = p.code.trim().trim_end_matches(';').to_string();
        if !body.to_uppercase().starts_with("BEGIN") && !body.to_uppercase().starts_with("DECLARE")
        {
            body = format!("BEGIN\n{body};\nEND")
        }
        let pgdef = |sig: String| {
            let mut tag = "$dbdrawer$".to_string();
            while body.contains(&tag) {
                tag.insert(tag.len() - 1, '_')
            }
            format!("{sig}\nLANGUAGE plpgsql AS {tag}\n{body};\n{tag}")
        };
        let statement = if p.kind == "trigger" {
            let Some(t) = d.tables.iter().find(|t| t.id == p.table_id) else {
                continue;
            };
            let table = quote(&t.name);
            let time = format!(
                "{} {}",
                p.timing,
                p.events.join(if ms { ", " } else { " OR " })
            );
            if ms {
                format!("CREATE TRIGGER {name} ON {table}\n{time} AS\n{body}")
            } else {
                let header = format!("CREATE TRIGGER {name} {time} ON {table} FOR EACH ROW");
                if pg {
                    let helper = quote(&format!("{}_trigger_fn", p.name));
                    format!(
                        "{};\n{header} EXECUTE FUNCTION {helper}()",
                        pgdef(format!("CREATE FUNCTION {helper}() RETURNS trigger"))
                    )
                } else {
                    format!("{header}\n{body}")
                }
            }
        } else {
            let args = if ms && p.kind == "procedure" {
                format!(" {}", p.parameters)
            } else {
                format!("({})", p.parameters)
            };
            let suffix = if p.kind == "function" {
                format!(" RETURNS {}", p.returns)
            } else {
                String::new()
            };
            let sig = format!("CREATE {} {name}{args}{suffix}", p.kind.to_uppercase());
            if pg {
                pgdef(sig)
            } else {
                format!("{sig}{}\n{body}", if ms { " AS" } else { "" })
            }
        };
        let _ = writeln!(
            out,
            "\n{statement}{}",
            if mysql {
                delimiter.as_str()
            } else if ms {
                ";\nGO"
            } else {
                ";"
            }
        );
    }
    if mysql && !routines.is_empty() {
        out.push_str("DELIMITER ;\n")
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_matches_selection() {
        let db = Project::parse(include_str!("../tienda_online.dbdrawer")).unwrap();
        let ctx = Context::default();
        let mut e = Export::default();
        e.skip.insert(db.tables[0].id.clone());
        let Preview::Text(text) = e.render_preview(&ctx, &db).unwrap() else {
            panic!()
        };
        assert_eq!(text.matches("CREATE TABLE").count(), 5);
        assert_eq!(text.as_bytes(), e.bytes(&db).unwrap());
        e.format = "PDF".into();
        e.landscape = false;
        let Preview::Image(_, size) = e.render_preview(&ctx, &db).unwrap() else {
            panic!()
        };
        let (w, h, _, nx, ny) = e.layout(size.x, size.y);
        assert!(h > w);
        assert_eq!((nx, ny), (1, 1));
        e.tile = true;
        let (_, _, _, nx, ny) = e.layout(size.x, size.y);
        assert!(nx * ny > 1);
        let bytes = e.bytes(&db).unwrap();
        assert_eq!(
            String::from_utf8_lossy(&bytes)
                .matches("/Type /Page\n")
                .count(),
            (nx * ny) as usize
        );
    }

    #[test]
    fn mysql_view_and_enum_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("demo.sql");
        for engine in ["MySQL", "MariaDB"] {
            fs::write(&file, "CREATE TABLE test (id INT PRIMARY KEY, state ENUM('Yes','A, B','O''Neil','character varying('));
                CREATE TABLE report (id INT);
                DROP TABLE IF EXISTS `report`;
                CREATE ALGORITHM=UNDEFINED DEFINER=`demo`@`localhost` SQL SECURITY DEFINER VIEW `report` AS SELECT id FROM test;
                CREATE TABLE orders (item INT, FOREIGN KEY(item) REFERENCES test(id));").unwrap();
            for _ in 0..2 {
                let mut input = crate::import_sql::Import::new(engine);
                input.file(&file).unwrap();
                input.analyze();
                assert_eq!(input.warning_count(), 0);
                let db = input.finish().unwrap();
                assert_eq!(db.tables.len(), 2);
                assert_eq!(db.refs.len(), 1);
                assert_eq!(
                    db.tables[0].cols[1].ty,
                    "enum('Yes','A, B','O''Neil','character varying(')"
                );
                fs::write(&file, sql(&db)).unwrap();
            }
        }
    }
    #[test]
    fn mysql_storage_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("test.sql");
        fs::write(&file,"CREATE TABLE demo (id int NOT NULL, code int, region int) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci ROW_FORMAT=DYNAMIC;
            ALTER TABLE demo ADD PRIMARY KEY(id) USING BTREE, ADD UNIQUE KEY u (code,region) USING BTREE, ADD KEY idx (region) USING BTREE;
            ALTER TABLE demo MODIFY id int NOT NULL AUTO_INCREMENT, AUTO_INCREMENT=123;").unwrap();
        let mut previous = None;
        for _ in 0..2 {
            let mut input = crate::import_sql::Import::new("MySQL");
            input.file(&file).unwrap();
            input.analyze();
            assert_eq!(input.warning_count(), 0);
            let db =
                Project::parse(&serde_json::to_string(&input.finish().unwrap()).unwrap()).unwrap();
            let out = sql(&db);
            let counts = [
                "CREATE TABLE",
                "AUTO_INCREMENT",
                "ROW_FORMAT=DYNAMIC",
                "UNIQUE KEY",
                "USING BTREE",
                "FOREIGN KEY",
                "ENGINE=InnoDB",
                "COLLATE=utf8mb4_unicode_ci",
                "DEFAULT CHARSET=utf8mb4",
            ]
            .map(|s| out.matches(s).count());
            assert_eq!(counts, [1, 2, 1, 1, 3, 0, 1, 1, 1]);
            assert!(out.contains("AUTO_INCREMENT=123"));
            assert!(out.contains("UNIQUE KEY `u` USING BTREE (`code`, `region`)"));
            if let Some(first) = previous {
                assert!(first == out);
            }
            fs::write(&file, &out).unwrap();
            previous = Some(out);
        }
    }
    #[test]
    fn export_unique_target() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("demo.sql");
        fs::write(&file, "CREATE TABLE a (code INT UNSIGNED UNIQUE); CREATE TABLE b (item INT UNSIGNED, FOREIGN KEY(item) REFERENCES a(code));").unwrap();
        for _ in 0..2 {
            let mut input = crate::import_sql::Import::new("MySQL");
            input.file(&file).unwrap();
            input.analyze();
            let db = input.finish().unwrap();
            assert_eq!(db.refs.len(), 1);
            assert!(db.tables[0].cols[0].unique);
            assert_eq!(db.tables[0].cols[0].ty, "int unsigned");
            fs::write(&file, sql(&db)).unwrap();
        }
    }
    #[test]
    fn import_exported_tables() {
        let db = Project::parse(include_str!("../tienda_online.dbdrawer")).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("shop.sql");
        fs::write(&file, sql(&db)).unwrap();
        let mut input = crate::import_sql::Import::new(&db.engine);
        input.file(&file).unwrap();
        input.analyze();
        let restored = input.finish().unwrap();
        assert_eq!(restored.tables.len(), db.tables.len());
        assert_eq!(restored.refs.len(), db.refs.len());
    }
    #[test]
    fn example_exports() {
        let db = Project::parse(include_str!("../tienda_online.dbdrawer")).unwrap();
        let svg = diagram(&db, true);
        assert!(svg.contains("<path fill=") && svg.contains("stroke-dasharray='6 4'"));
        assert_eq!(svg.matches("<circle ").count(), db.refs.len() * 2);
        assert!(svg.contains("Catálogo"));
        let mut e = Export::default();
        let sql = String::from_utf8(e.bytes(&db).unwrap()).unwrap();
        assert_eq!(sql.matches("CREATE TABLE").count(), 6);
        for word in ["FOREIGN KEY", "FUNCTION", "PROCEDURE", "TRIGGER"] {
            assert!(sql.contains(word), "{word}")
        }
        for (format, signature) in [("JSON", "{"), ("PDF", "%PDF"), ("SVG", "<svg")] {
            e.format = format.into();
            let bytes = e.bytes(&db).unwrap();
            assert!(bytes.starts_with(signature.as_bytes()));
        }
        e.format = "PNG".into();
        assert!(e.bytes(&db).unwrap().starts_with(b"\x89PNG\r\n\x1a\n"));
        e.format = "PDF".into();
        e.tile = true;
        e.landscape = false;
        let tiled = e.bytes(&db).unwrap();
        assert!(
            String::from_utf8_lossy(&tiled)
                .matches("/Type /Page\n")
                .count()
                > 1
        );
        e.format = "SQL".into();
        e.skip.insert(db.tables[0].id.clone());
        assert_eq!(
            String::from_utf8(e.bytes(&db).unwrap())
                .unwrap()
                .matches("CREATE TABLE")
                .count(),
            5
        );
    }
}
