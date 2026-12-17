//! Recursos compartidos por todas las pantallas de la versión nativa.
use super::*;
pub const BG: Color32 = Color32::from_rgb(16, 18, 19);
pub const SURFACE: Color32 = Color32::from_rgb(24, 26, 28);
pub const CARD: Color32 = Color32::from_rgb(32, 35, 38);
pub const RAISED: Color32 = Color32::from_rgb(41, 45, 49);
pub const LINE: Color32 = Color32::from_rgb(55, 59, 65);
pub const ACCENT: Color32 = Color32::from_rgb(167, 139, 250);
pub const MINT: Color32 = Color32::from_rgb(93, 216, 205);
pub const TEXT: Color32 = Color32::from_rgb(241, 243, 245);
pub const MUTED: Color32 = Color32::from_rgb(156, 163, 175);
pub const GOLD: Color32 = Color32::from_rgb(245, 185, 66);
pub const BLUE: Color32 = Color32::from_rgb(96, 165, 250);
pub const DANGER: Color32 = Color32::from_rgb(255, 132, 145);
const SELECTED: Color32 = Color32::from_rgb(51, 43, 76);
const RADIUS: u8 = 7;
const GAP: f32 = 8.;
pub const INTER: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
pub const SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");
pub const MONO: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf");

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Semibold".into()))
}
pub fn install(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    fonts.families.insert(semibold(14.).family, fallback);
    for (name, bytes, family) in [
        ("Inter", INTER, FontFamily::Proportional),
        ("Inter SemiBold", SEMIBOLD, semibold(14.).family),
        ("JetBrains Mono", MONO, FontFamily::Monospace),
        ("Lucide", Icon::BYTES, Icon::font(16.).family),
    ] {
        fonts
            .font_data
            .insert(name.into(), FontData::from_static(bytes).into());
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, name.into());
    }
    ctx.set_fonts(fonts);
    ctx.set_visuals(Visuals::dark());
    ctx.style_mut(|s| {
        s.spacing.item_spacing = Vec2::splat(GAP);
        s.spacing.button_padding = vec2(11., 7.);
        s.spacing.interact_size.y = 31.;
        s.spacing.icon_width = 16.;
        for (style, id) in [
            (TextStyle::Heading, semibold(17.)),
            (TextStyle::Button, semibold(13.)),
            (TextStyle::Body, FontId::proportional(13.5)),
            (TextStyle::Small, FontId::proportional(12.)),
            (TextStyle::Monospace, FontId::monospace(13.)),
        ] {
            s.text_styles.insert(style, id);
        }
        let v = &mut s.visuals;
        v.panel_fill = SURFACE;
        v.window_fill = SURFACE;
        v.extreme_bg_color = BG;
        v.faint_bg_color = CARD;
        v.code_bg_color = BG;
        v.hyperlink_color = BLUE;
        v.error_fg_color = DANGER;
        v.warn_fg_color = GOLD;
        v.window_stroke = Stroke::new(1_f32, LINE);
        v.window_corner_radius = 14.into();
        v.menu_corner_radius = 9.into();
        v.selection.bg_fill = SELECTED;
        v.selection.stroke = Stroke::new(1.5_f32, ACCENT);
        let w = &mut v.widgets;
        for (state, bg, fg, border) in [
            (&mut w.noninteractive, SURFACE, TEXT, LINE),
            (&mut w.inactive, RAISED, TEXT, LINE),
            (&mut w.hovered, Color32::from_rgb(54, 57, 65), TEXT, MUTED),
            (&mut w.active, SELECTED, ACCENT, ACCENT),
            (&mut w.open, SELECTED, TEXT, ACCENT),
        ] {
            state.bg_fill = bg;
            state.weak_bg_fill = bg;
            state.bg_stroke = Stroke::new(1_f32, border);
            state.fg_stroke = Stroke::new(1.4_f32, fg);
            state.corner_radius = RADIUS.into();
            state.expansion = 0.;
        }
    });
}
pub fn card() -> Frame {
    Frame::new()
        .fill(SURFACE)
        .corner_radius(15)
        .stroke(Stroke::new(1_f32, LINE))
        .inner_margin(22)
        .shadow(Shadow {
            offset: [0, 10],
            blur: 32,
            spread: 1,
            color: Color32::from_black_alpha(86),
        })
}
pub fn primary(ui: &mut Ui, label: &str) -> Response {
    let mut b = Button::new(RichText::new(label).font(semibold(13.)).color(BG))
        .fill(ACCENT)
        .stroke(Stroke::NONE)
        .min_size(vec2(92., 34.));
    if ui
        .ctx()
        .read_response(ui.next_auto_id())
        .is_some_and(|r| r.hovered() || r.has_focus())
    {
        b = b.fill(Color32::from_rgb(189, 168, 255));
    }
    ui.add(b).on_hover_cursor(CursorIcon::PointingHand)
}
pub fn secondary(ui: &mut Ui, icon: Icon, label: &str) -> Response {
    let mut job = text::LayoutJob::default();
    job.append(
        &icon.glyph().to_string(),
        0.,
        TextFormat {
            font_id: Icon::font(15.),
            color: TEXT,
            ..Default::default()
        },
    );
    job.append(
        label,
        7.,
        TextFormat {
            font_id: semibold(12.5),
            color: TEXT,
            ..Default::default()
        },
    );
    ui.add(Button::new(job).min_size(vec2(0., 34.)))
        .on_hover_cursor(CursorIcon::PointingHand)
}
pub fn badge(ui: &mut Ui, label: &str, color: Color32) {
    let galley = ui
        .painter()
        .layout_no_wrap(label.into(), semibold(11.5), color);
    let (rect, _) = ui.allocate_exact_size(galley.size() + vec2(16., 8.), Sense::hover());
    ui.painter()
        .rect_filled(rect, 6, color.gamma_multiply(0.12));
    ui.painter().galley(rect.min + vec2(8., 4.), galley, color);
}
pub fn tool(ui: &mut Ui, icon: Icon, tip: &str, selected: bool) -> Response {
    let r = ui.add_sized(
        [31., 31.],
        Button::new(icon.text(17.).color(if selected { ACCENT } else { TEXT }))
            .selected(selected)
            .frame(selected),
    );
    r.on_hover_text(tip)
        .on_hover_cursor(CursorIcon::PointingHand)
}
pub fn button(ui: &mut Ui, icon: Icon, tip: &str) -> bool {
    tool(ui, icon, tip, false).clicked()
}
pub fn nav(ui: &mut Ui, icon: Icon, label: &str, active: bool, tip: &str) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(60., 49.), Sense::click());
    r.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, active, label));
    let r = r.on_hover_text(tip);
    if active || r.hovered() || r.has_focus() {
        ui.painter()
            .rect_filled(rect, 10, if active { SELECTED } else { CARD });
        if active {
            ui.painter().rect_filled(
                Rect::from_center_size(rect.left_center() + vec2(1., 0.), vec2(3., 23.)),
                2,
                ACCENT,
            );
        }
    }
    let color = if active {
        ACCENT
    } else if r.hovered() || r.has_focus() {
        TEXT
    } else {
        MUTED
    };
    icon.paint(ui, r.rect.center() - vec2(0., 9.), 18., color);
    ui.painter().text(
        r.rect.center() + vec2(0., 12.),
        Align2::CENTER_CENTER,
        label,
        semibold(10.5),
        color,
    );
    r.on_hover_cursor(CursorIcon::PointingHand)
}
pub fn surface() -> Frame {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1_f32, LINE))
        .corner_radius(10)
        .inner_margin(14)
}
pub fn field_label(ui: &mut Ui, title: &str) {
    ui.label(RichText::new(title).font(semibold(12.5)).color(MUTED));
}
pub fn tabs(ui: &mut Ui, value: &mut String, options: &[(Icon, &str, &str)]) {
    let gap = 4.;
    let width = ((ui.available_width() - gap * (options.len() - 1) as f32 - 10.)
        / options.len() as f32)
        .floor();
    Frame::new()
        .fill(BG)
        .corner_radius(10)
        .inner_margin(5)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for &(icon, key, label) in options {
                    let (rect, r) = ui.allocate_exact_size(vec2(width, 34.), Sense::click());
                    if r.clicked() {
                        *value = key.into()
                    }
                    let active = value == key;
                    r.widget_info(|| {
                        WidgetInfo::selected(WidgetType::SelectableLabel, true, active, label)
                    });
                    let hot = r.hovered() || r.has_focus();
                    if active || hot {
                        ui.painter()
                            .rect_filled(rect, 7, if active { SELECTED } else { RAISED });
                    }
                    let color = if active {
                        ACCENT
                    } else if hot {
                        TEXT
                    } else {
                        MUTED
                    };
                    let g = ui
                        .painter()
                        .layout_no_wrap(label.into(), semibold(13.), color);
                    let x = rect.center().x - (g.size().x + 23.) / 2.;
                    icon.paint(ui, pos2(x + 8., rect.center().y), 16., color);
                    ui.painter()
                        .galley(pos2(x + 23., rect.center().y - g.size().y / 2.), g, color);
                    r.on_hover_cursor(CursorIcon::PointingHand);
                }
            });
        });
}
pub fn modal_title(ui: &mut Ui, icon: Icon, title: &str, context: &str) -> bool {
    let mut close = false;
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(40.), Sense::hover());
        ui.painter().rect_filled(rect, 10, SELECTED);
        icon.paint(ui, rect.center(), 21., ACCENT);
        ui.add_space(2.);
        ui.heading(RichText::new(title).font(semibold(20.)));
        if !context.is_empty() {
            badge(ui, context, MINT);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            close = button(ui, Icon::X, "Cerrar")
        });
    });
    ui.add_space(4.);
    ui.separator();
    close
}
pub fn search(ui: &mut Ui, value: &mut String) {
    Frame::new()
        .fill(BG)
        .stroke(Stroke::new(1_f32, LINE))
        .corner_radius(RADIUS)
        .inner_margin(Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(Icon::Search.text(15.).color(MUTED));
                ui.add(
                    TextEdit::singleline(value)
                        .frame(false)
                        .hint_text("Filtrar…")
                        .desired_width(ui.available_width()),
                );
            });
        });
}

#[test]
fn embedded_design_resources() {
    let ctx = eframe::egui::Context::default();
    install(&ctx);
    let _ = ctx.run(Default::default(), |ctx| {
        ctx.fonts(|fonts| {
            for font in [
                FontId::proportional(14.),
                semibold(15.),
                FontId::monospace(13.),
            ] {
                assert!(fonts.has_glyphs(&font, "Configuración · Ñ ¿Cómo?"));
            }
            for icon in [
                Icon::Workflow,
                Icon::Grid2x2Plus,
                Icon::Search,
                Icon::Settings2,
                Icon::Trash2,
                Icon::Table2,
            ] {
                assert!(fonts.has_glyph(&Icon::font(17.), icon.glyph()));
            }
        });
    });
}
