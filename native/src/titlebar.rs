use super::*;

fn control(
    ui: &mut Ui,
    label: &str,
    close: bool,
    draw: impl FnOnce(&Painter, Pos2, Stroke),
) -> bool {
    let (rect, r) = ui.allocate_exact_size(vec2(44., 36.), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, label));
    if r.hovered() || r.has_focus() {
        ui.painter().rect_filled(
            rect,
            4,
            if close {
                Color32::from_rgb(187, 48, 66)
            } else {
                RAISED
            },
        );
    }
    draw(
        ui.painter(),
        rect.center(),
        Stroke::new(1.35_f32, if r.hovered() { TEXT } else { MUTED }),
    );
    r.on_hover_text(label).clicked()
}

impl Drawer {
    fn go_home(&mut self) {
        self.transition = None;
        self.home = true;
        self.welcome_filter.clear();
        if let Some(path) = self.folder.clone() {
            self.browse(path)
        }
    }
    fn document_tabs(&mut self, ui: &mut Ui) {
        let width = (ui.available_width() - 460.).clamp(144., self.tabs.len() as f32 * 190.);
        let mut action = None;
        ui.allocate_ui_with_layout(
            vec2(width, 34.),
            Layout::left_to_right(Align::Center),
            |ui| {
                ScrollArea::horizontal()
                    .id_salt("documents")
                    .max_width(width)
                    .scroll_bar_visibility(scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                    .show(ui, |ui| {
                        ui.horizontal_centered(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.;
                            let tab_width = (width / self.tabs.len() as f32 - 4.).clamp(135., 186.);
                            for i in 0..self.tabs.len() {
                                let (db, dirty, path) = self.tab_info(i);
                                let active = !self.home && self.active == i;
                                let (rect, _) =
                                    ui.allocate_exact_size(vec2(tab_width, 29.), Sense::hover());
                                let mut body = rect;
                                body.max.x -= 25.;
                                let select =
                                    ui.interact(body, ui.id().with(("switch", i)), Sense::click());
                                let pos = rect.right_center() - vec2(13., 0.);
                                let close = ui.interact(
                                    Rect::from_center_size(pos, vec2(24., 25.)),
                                    ui.id().with(("close", i)),
                                    Sense::click(),
                                );
                                if active || select.hovered() || close.hovered() {
                                    ui.painter().rect_filled(rect, 6, RAISED);
                                }
                                let ink = if active { TEXT } else { MUTED };
                                let icon = rect.left_center() + vec2(14., 0.);
                                if dirty {
                                    ui.painter().circle_filled(icon, 3.5, GOLD);
                                } else {
                                    Icon::Database.paint(
                                        ui,
                                        icon,
                                        14.,
                                        if active { MINT } else { MUTED },
                                    );
                                }
                                let mut label = body;
                                label.min.x += 27.;
                                ui.painter().with_clip_rect(label).text(
                                    label.left_center(),
                                    Align2::LEFT_CENTER,
                                    &db.name,
                                    semibold(13.),
                                    ink,
                                );
                                Icon::X.paint(
                                    ui,
                                    pos,
                                    14.,
                                    if close.hovered() { TEXT } else { MUTED },
                                );
                                if select
                                    .on_hover_text(
                                        path.map(|p| p.display().to_string()).unwrap_or_else(
                                            || format!("{} · {}", db.name, db.engine),
                                        ),
                                    )
                                    .clicked()
                                {
                                    action = Some((i, false));
                                }
                                if close.on_hover_text("Cerrar pestaña").clicked() {
                                    action = Some((i, true));
                                }
                                let key = ui.id().with("last_active");
                                if active
                                    && ui.data(|d| d.get_temp::<(usize, usize)>(key))
                                        != Some((i, self.tabs.len()))
                                {
                                    ui.scroll_to_rect(rect, None);
                                    ui.data_mut(|d| d.insert_temp(key, (i, self.tabs.len())));
                                }
                            }
                        });
                    });
            },
        );
        if let Some((i, closing)) = action {
            self.switch_tab(i);
            if closing {
                if self.changed {
                    self.panel = Some(Panel::Exit(false));
                } else {
                    self.close_tab();
                }
            }
        }
    }
    pub fn titlebar(&mut self, ctx: &Context) {
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or_default());
        let maximize = || ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
        TopBottomPanel::top("window_title")
            .exact_height(44.)
            .frame(
                Frame::new()
                    .fill(SURFACE)
                    .inner_margin(Margin::symmetric(5, 4)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(4.);
                    let brand = ui.add(
                        Button::image_and_text(
                            (self.logo.id(), vec2(23., 23.)),
                            RichText::new("DBDrawer").font(semibold(14.)),
                        )
                        .frame(false),
                    );
                    if !self.home && brand.on_hover_text("Espacios de trabajo").clicked() {
                        self.go_home()
                    }
                    ui.add_space(5.);
                    ui.separator();
                    if self.tabs.is_empty() {
                        badge(ui, "Espacios de trabajo", MINT);
                    } else {
                        self.document_tabs(ui);
                    }
                    if button(ui, Icon::Plus, "Nuevo proyecto") {
                        self.action(11)
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 0.;
                        if control(ui, "Cerrar", true, |p, c, s| {
                            for dy in [-5., 5.] {
                                let d = vec2(5., dy);
                                p.line_segment([c - d, c + d], s);
                            }
                        }) {
                            ctx.send_viewport_cmd(ViewportCommand::Close)
                        }
                        if control(
                            ui,
                            if maximized { "Restaurar" } else { "Maximizar" },
                            false,
                            |p, c, s| {
                                let rect = Rect::from_center_size(c, Vec2::splat(10.));
                                if maximized {
                                    let back = rect.translate(vec2(2., -2.));
                                    p.line_segment([back.left_top(), back.right_top()], s);
                                    p.line_segment([back.right_top(), back.right_bottom()], s);
                                }
                                p.rect_stroke(rect, 1, s, StrokeKind::Inside);
                            },
                        ) {
                            maximize()
                        }
                        if control(ui, "Minimizar", false, |p, c, s| {
                            p.line_segment([c - vec2(5., 0.), c + vec2(5., 0.)], s);
                        }) {
                            ctx.send_viewport_cmd(ViewportCommand::Minimized(true))
                        }
                        ui.add_space(7.);
                        ui.separator();
                        ui.add_space(7.);
                        if !self.home
                            && tool(ui, Icon::PanelLeft, "Mostrar u ocultar panel", self.sidebar)
                                .clicked()
                        {
                            self.action(7)
                        }
                        ui.add_space(8.);
                        if secondary(ui, Icon::CodeXml, "Importar SQL").clicked() {
                            self.message.clear();
                            let engine = if self.home {
                                &self.prefs.engine
                            } else {
                                &self.db.engine
                            };
                            self.panel =
                                Some(Panel::Import(Box::new(import_sql::Import::new(engine))));
                        }
                        let (_, drag) =
                            ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
                        if drag.double_clicked() {
                            maximize()
                        } else if drag.drag_started_by(PointerButton::Primary) {
                            ctx.send_viewport_cmd(ViewportCommand::StartDrag)
                        }
                    });
                });
            });
    }
}

pub fn resize(ctx: &Context) {
    use ResizeDirection::*;
    let Some((p, screen, pressed)) = ctx.input(|i| {
        if i.viewport().maximized == Some(true) || i.viewport().fullscreen == Some(true) {
            return None;
        }
        Some((
            i.pointer.hover_pos()?,
            i.screen_rect(),
            i.pointer.primary_pressed(),
        ))
    }) else {
        return;
    };
    let l = p.x - screen.left() < 5.;
    let r = screen.right() - p.x < 5.;
    let t = p.y - screen.top() < 4.;
    let b = screen.bottom() - p.y < 5.;
    let (dir, cursor) = match (l, r, t, b) {
        (true, _, true, _) => (NorthWest, CursorIcon::ResizeNwSe),
        (_, true, true, _) => (NorthEast, CursorIcon::ResizeNeSw),
        (true, _, _, true) => (SouthWest, CursorIcon::ResizeNeSw),
        (_, true, _, true) => (SouthEast, CursorIcon::ResizeNwSe),
        (true, _, _, _) => (West, CursorIcon::ResizeHorizontal),
        (_, true, _, _) => (East, CursorIcon::ResizeHorizontal),
        (_, _, true, _) => (North, CursorIcon::ResizeVertical),
        (_, _, _, true) => (South, CursorIcon::ResizeVertical),
        _ => return,
    };
    ctx.set_cursor_icon(cursor);
    if pressed {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir))
    }
}
#[test]
fn window_controls_and_import_at_minimum_size() {
    let ctx = Context::default();
    design::install(&ctx);
    let logo = ctx.load_texture("test", ColorImage::filled([1, 1], TEXT), Default::default());
    let mut app = Drawer::new(logo, Prefs::default());
    let render = |app: &mut Drawer, events: Vec<Event>| {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900., 600.))),
                events,
                ..Default::default()
            },
            |ctx| {
                app.titlebar(ctx);
                resize(ctx)
            },
        )
    };
    let click = |app: &mut Drawer, pos: Pos2| {
        let mut commands = vec![];
        for pressed in [true, false] {
            let out = render(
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
            commands.extend(out.viewport_output[&ViewportId::ROOT].commands.clone());
        }
        commands
    };
    render(&mut app, vec![]);
    render(&mut app, vec![]);
    assert!(click(&mut app, pos2(873., 22.)).contains(&ViewportCommand::Close));
    assert!(click(&mut app, pos2(829., 22.)).contains(&ViewportCommand::Maximized(true)));
    assert!(click(&mut app, pos2(785., 22.)).contains(&ViewportCommand::Minimized(true)));
    assert!(
        click(&mut app, pos2(899., 599.))
            .contains(&ViewportCommand::BeginResize(ResizeDirection::SouthEast))
    );
    click(&mut app, pos2(670., 22.));
    assert!(matches!(app.panel, Some(Panel::Import(_))));
    app.panel = None;
    app.load(Project::new("one", "MySQL"), None);
    app.changed = true;
    app.load(Project::new("two", "MySQL"), None);
    app.changed = true;
    render(&mut app, vec![]);
    render(&mut app, vec![]);
    click(&mut app, pos2(190., 22.));
    assert_eq!(app.db.name, "one");
    render(&mut app, vec![]);
    click(&mut app, pos2(630., 22.));
    assert!(matches!(app.panel, Some(Panel::Import(_))) && app.changed);
}
