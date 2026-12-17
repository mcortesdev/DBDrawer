use super::*;

// Doce iconos, el porcentaje y cuatro separadores. Se reserva espacio para
// los controles incluso con el panel a su anchura máxima.
#[derive(Clone, Copy)]
struct Metrics {
    side: f32,
    gap: f32,
}
impl Metrics {
    fn new(width: f32) -> Self {
        let gap = if width < 510. { 2. } else { 4. };
        Self {
            gap,
            side: ((width - 32. - 14. - 52. - 4. - 16. * gap) / 12.)
                .floor()
                .clamp(22., 34.),
        }
    }
    fn width(self) -> f32 {
        12. * self.side + 52. + 4. + 16. * self.gap + 14.
    }
}
pub fn map_lift(width: f32) -> f32 {
    if (width - Metrics::new(width).width()) * 0.5 < 166. {
        66.
    } else {
        0.
    }
}
fn divider(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(1., 21.), Sense::hover());
    ui.painter().rect_filled(r, 0, LINE);
}
fn control(ui: &mut Ui, icon: Icon, tip: &str, side: f32, active: bool, enabled: bool) -> bool {
    let (r, response) = ui.allocate_exact_size(
        vec2(side, 33.),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    response.widget_info(|| WidgetInfo::selected(WidgetType::Button, enabled, active, tip));
    let hot = enabled && (response.hovered() || response.has_focus());
    if hot || active {
        ui.painter().rect_filled(
            r,
            7,
            if active {
                ACCENT.gamma_multiply(0.21)
            } else {
                RAISED
            },
        );
    }
    let color = if !enabled {
        MUTED.gamma_multiply(0.45)
    } else if active {
        ACCENT
    } else if hot {
        TEXT
    } else {
        Color32::from_gray(200)
    };
    icon.paint(ui, r.center(), if side < 27. { 15. } else { 17. }, color);
    let response = response.on_hover_text(tip);
    enabled && response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}
impl Drawer {
    pub fn shortcut_tip(&self, i: usize) -> String {
        format!("{}   ·   {}", SHORTCUTS[i].0, self.prefs.keys[i])
    }
    pub fn floating_tools(&mut self, ctx: &Context, area: Rect) {
        let metrics = Metrics::new(area.width());
        let width = metrics.width();
        Area::new(Id::new("canvas_tools"))
            .order(Order::Middle)
            .movable(false)
            .fixed_pos(pos2(area.center().x - width / 2., area.bottom() - 66.))
            .default_size(vec2(width, 47.))
            .show(ctx, |ui| {
                Frame::new()
                    .inner_margin(6)
                    .fill(CARD)
                    .stroke(Stroke::new(1_f32, Color32::from_rgb(68, 72, 81)))
                    .corner_radius(13)
                    .shadow(Shadow {
                        offset: [0, 5],
                        blur: 18,
                        spread: 0,
                        color: Color32::from_black_alpha(100),
                    })
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.x = metrics.gap;
                        ui.horizontal(|ui| {
                            let side = metrics.side;
                            let toggle = if self.sidebar {
                                "Ocultar panel"
                            } else {
                                "Mostrar panel"
                            };
                            if control(
                                ui,
                                Icon::PanelLeft,
                                &format!("{toggle}   ·   {}", self.prefs.keys[7]),
                                side,
                                false,
                                true,
                            ) {
                                self.action(7)
                            }
                            divider(ui);
                            if control(
                                ui,
                                Icon::MousePointer2,
                                "Seleccionar",
                                side,
                                !self.hand,
                                true,
                            ) {
                                self.hand = false
                            }
                            if control(ui, Icon::Hand, "Desplazar", side, self.hand, true) {
                                self.hand = true
                            }
                            divider(ui);
                            for (i, icon) in [
                                (2, Icon::Grid2x2Plus),
                                (3, Icon::Workflow),
                                (4, Icon::Group),
                                (5, Icon::Network),
                            ] {
                                if control(ui, icon, &self.shortcut_tip(i), side, false, true) {
                                    self.action(i)
                                }
                            }
                            divider(ui);
                            let previous_zoom = self.zoom;
                            if control(ui, Icon::Minus, "Alejar", side, false, self.zoom > 0.03) {
                                self.zoom = (self.zoom / 1.15).max(0.03)
                            }
                            let (rect, r) = ui.allocate_exact_size(vec2(52., 33.), Sense::click());
                            if r.hovered() || r.has_focus() {
                                ui.painter().rect_filled(rect, 7, RAISED);
                            }
                            ui.painter().text(
                                rect.center(),
                                Align2::CENTER_CENTER,
                                format!("{:.0}%", self.zoom * 100.),
                                semibold(12.5),
                                TEXT,
                            );
                            if r.on_hover_text("Restablecer a 100 %")
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .clicked()
                            {
                                self.zoom = 1.
                            }
                            if control(ui, Icon::Plus, "Acercar", side, false, self.zoom < 3.) {
                                self.zoom = (self.zoom * 1.15).min(3.)
                            }
                            if previous_zoom != self.zoom {
                                self.pan *= self.zoom / previous_zoom;
                            }
                            if control(ui, Icon::Maximize, &self.shortcut_tip(6), side, false, true)
                            {
                                self.action(6)
                            }
                            divider(ui);
                            if control(
                                ui,
                                Icon::Undo2,
                                &self.shortcut_tip(8),
                                side,
                                false,
                                !self.past.is_empty(),
                            ) {
                                self.action(8)
                            }
                            if control(
                                ui,
                                Icon::Redo2,
                                &self.shortcut_tip(9),
                                side,
                                false,
                                !self.future.is_empty(),
                            ) {
                                self.action(9)
                            }
                        });
                    });
            });
    }
}

#[test]
fn fits_narrow_canvas() {
    for width in 400..1400 {
        let m = Metrics::new(width as f32);
        assert!(m.width() <= width as f32 - 12.);
        assert!(map_lift(width as f32) > 0. || m.width() + 302. < width as f32);
    }
}

#[test]
fn floating_tools_do_not_clear_canvas_selection() {
    let ctx = Context::default();
    design::install(&ctx);
    let logo = ctx.load_texture("test", ColorImage::filled([1, 1], TEXT), Default::default());
    let mut app = Drawer::new(logo, Prefs::default());
    app.load(
        Project::parse(include_str!("../tienda_online.dbdrawer")).unwrap(),
        None,
    );
    app.selected.insert(app.db.tables[0].id.clone());
    let render = |app: &mut Drawer, events: Vec<Event>| {
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900., 600.))),
                events,
                ..Default::default()
            },
            |ctx| app.canvas(ctx),
        );
    };
    for _ in 0..4 {
        render(&mut app, vec![])
    }
    let bar = ctx
        .memory(|m| m.area_rect(Id::new("canvas_tools")))
        .unwrap();
    assert!((bar.center().x - 450.).abs() < 2.);
    let click = |app: &mut Drawer, x: f32| {
        let pos = bar.left_center() + vec2(x, 0.);
        for pressed in [true, false] {
            render(
                app,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
    };
    click(&mut app, 24.);
    assert!(!app.sidebar);
    click(&mut app, 105.);
    assert!(app.hand);
    click(&mut app, 147.);
    assert!(matches!(app.panel, Some(Panel::Table(_))));
    assert_eq!(app.selected.len(), 1);
}
