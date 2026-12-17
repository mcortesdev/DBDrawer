use super::*;

// La clave del motor coincide con el valor guardado en los proyectos.
fn svg(engine: &str) -> Option<&'static [u8]> {
    Some(match engine {
        "PostgreSQL" => include_bytes!("../../src/assets/engines/postgresql.svg"),
        "MySQL" => include_bytes!("../../src/assets/engines/mysql.svg"),
        "MariaDB" => include_bytes!("../../src/assets/engines/mariadb.svg"),
        "SQL Server" => include_bytes!("../../src/assets/engines/microsoftsqlserver.svg"),
        "SQLite" => include_bytes!("../../src/assets/engines/sqlite.svg"),
        "Supabase" => include_bytes!("../../src/assets/engines/supabase.svg"),
        _ => return None,
    })
}

fn raster(engine: &str) -> Option<ColorImage> {
    let tree = resvg::usvg::Tree::from_data(svg(engine)?, &Default::default()).ok()?;
    let mut map = resvg::tiny_skia::Pixmap::new(128, 128)?;
    resvg::render(&tree, Default::default(), &mut map.as_mut());
    Some(ColorImage::from_rgba_premultiplied([128, 128], map.data()))
}

#[derive(Default)]
pub struct Logos(std::collections::HashMap<&'static str, TextureHandle>);
impl Logos {
    pub fn paint(&mut self, ui: &Ui, name: &'static str, center: Pos2, size: f32) {
        let bg = Rect::from_center_size(center, Vec2::splat(size));
        ui.painter()
            .rect_filled(bg, (size * 0.23) as u8, Color32::from_rgb(238, 243, 248));
        if !self.0.contains_key(name) {
            if let Some(image) = raster(name) {
                self.0.insert(
                    name,
                    ui.ctx().load_texture(name, image, TextureOptions::LINEAR),
                );
            }
        }
        if let Some(texture) = self.0.get(name) {
            ui.painter().image(
                texture.id(),
                bg.shrink(size * 0.10),
                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                Color32::WHITE,
            );
        } else {
            Icon::Database.paint(ui, center, size * 0.6, BG)
        }
    }
    pub fn default_engine(&mut self, ui: &mut Ui, selected: &mut String) {
        ui.horizontal(|ui| {
            ui.label("Motor predeterminado");
            if let Some(&name) = ENGINES.iter().find(|&&e| e == selected.as_str()) {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(28.), Sense::hover());
                self.paint(ui, name, r.center(), 28.);
            }
            ComboBox::from_id_salt("engine")
                .selected_text(selected.as_str())
                .width(170.)
                .show_ui(ui, |ui| {
                    for engine in ENGINES {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(25.), Sense::hover());
                            self.paint(ui, engine, r.center(), 25.);
                            ui.selectable_value(selected, engine.into(), engine);
                        });
                    }
                });
        });
    }
    pub fn picker(&mut self, ui: &mut Ui, name: &mut String, selected: &mut String) {
        ui.label(RichText::new("Nombre del proyecto").font(semibold(13.)));
        ui.add(
            TextEdit::singleline(name)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(11, 9))
                .hint_text("mi_base"),
        );
        ui.add_space(6.);
        ui.label(RichText::new("Motor de base de datos").font(semibold(14.)));
        ui.label(
            RichText::new(
                "El motor determina los tipos de columna y la sintaxis del SQL que exportes.",
            )
            .color(MUTED)
            .small(),
        );
        ui.add_space(3.);
        let width = (ui.available_width() - 2. * ui.spacing().item_spacing.x) / 3.;
        let height = if ui.ctx().screen_rect().height() < 680. {
            93.
        } else {
            112.
        };
        for row in ENGINES.chunks(3) {
            ui.horizontal(|ui| {
                for &engine in row {
                    let (rect, r) = ui.allocate_exact_size(vec2(width, height), Sense::click());
                    let r = r.on_hover_cursor(CursorIcon::PointingHand);
                    if r.clicked() {
                        *selected = engine.into()
                    }
                    let active = selected == engine;
                    r.widget_info(|| {
                        WidgetInfo::selected(WidgetType::SelectableLabel, true, active, engine)
                    });
                    let focus = r.hovered() || r.has_focus();
                    let bg = if active {
                        ui.visuals().selection.bg_fill
                    } else if focus {
                        RAISED
                    } else {
                        CARD
                    };
                    let stroke = if active || r.has_focus() {
                        ACCENT
                    } else if focus {
                        MUTED
                    } else {
                        LINE
                    };
                    ui.painter().rect(
                        rect,
                        11,
                        bg,
                        Stroke::new(if active { 1.6_f32 } else { 1. }, stroke),
                        StrokeKind::Inside,
                    );
                    self.paint(ui, engine, rect.center() - vec2(0., 13.), height * 0.52);
                    ui.painter().text(
                        rect.center_bottom() - vec2(0., 19.),
                        Align2::CENTER_CENTER,
                        engine,
                        semibold(13.5),
                        if active { ACCENT } else { TEXT },
                    );
                    if active {
                        let p = rect.right_top() + vec2(-17., 17.);
                        ui.painter().circle_filled(p, 9., ACCENT);
                        Icon::Check.paint(ui, p, 13., BG);
                    }
                }
            });
        }
    }
}
#[test]
fn every_engine_has_a_visible_logo() {
    for engine in ENGINES {
        let image = raster(engine).unwrap();
        assert!(
            image.pixels.iter().filter(|p| p.a() > 100).count() > 250,
            "{engine}"
        );
    }
}
#[test]
fn select_engine_from_each_card() {
    let ctx = Context::default();
    design::install(&ctx);
    let mut logos = Logos::default();
    let mut name = String::from("inventario");
    let mut value = String::from("Supabase");
    let mut frame = |events: Vec<Event>| {
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(630., 600.))),
            events,
            ..Default::default()
        };
        let _ = ctx.run(raw, |ctx| {
            CentralPanel::default().show(ctx, |ui| logos.picker(ui, &mut name, &mut value));
        });
        value.clone()
    };
    frame(vec![]);
    for (i, engine) in ENGINES.iter().enumerate() {
        let pos = pos2(105. + (i % 3) as f32 * 208., 180. + (i / 3) as f32 * 101.);
        let click = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        frame(vec![Event::PointerMoved(pos), click(true)]);
        assert_eq!(frame(vec![click(false)]), *engine);
    }
    assert_eq!(name, "inventario");
    assert_eq!(logos.0.len(), ENGINES.len());
}
