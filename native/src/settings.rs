use super::*;

pub fn normalized(keys: &[String]) -> Result<Vec<String>, String> {
    let mut seen = std::collections::HashMap::new();
    let mut values = Vec::new();
    for (i, key) in keys.iter().enumerate() {
        let upper = key.trim().to_ascii_uppercase();
        let name = upper.strip_prefix("CTRL+").unwrap_or(&upper);
        let parsed = Key::from_name(name)
            .ok_or_else(|| format!("Tecla no válida para «{}».", SHORTCUTS[i].0))?;
        let value = upper.replace("CTRL+", "Ctrl+");
        if let Some(other) = seen.insert((upper.starts_with("CTRL+"), parsed), SHORTCUTS[i].0) {
            return Err(format!(
                "«{value}» está asignado a {other} y {}.",
                SHORTCUTS[i].0
            ));
        }
        values.push(value);
    }
    Ok(values)
}

fn toggle(ui: &mut Ui, label: &str, note: &str, checked: &mut bool) {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 44.), Sense::click());
    if r.clicked() {
        *checked = !*checked
    }
    r.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, *checked, label));
    let p = ui.painter();
    p.text(
        rect.left_center() - vec2(0., 10.),
        Align2::LEFT_CENTER,
        label,
        semibold(13.5),
        TEXT,
    );
    p.text(
        rect.left_center() + vec2(0., 10.),
        Align2::LEFT_CENTER,
        note,
        FontId::proportional(12.),
        MUTED,
    );
    let center = rect.right_center() - vec2(21., 0.);
    let track = Rect::from_center_size(center, vec2(38., 22.));
    if r.hovered() || r.has_focus() {
        p.rect_stroke(
            track.expand(2.),
            13,
            Stroke::new(1_f32, MUTED),
            StrokeKind::Outside,
        );
    }
    p.rect_filled(track, 11, if *checked { ACCENT } else { LINE });
    let t = ui.ctx().animate_bool(r.id, *checked);
    p.circle_filled(
        center + vec2(16. * t - 8., 0.),
        8.,
        if *checked { BG } else { TEXT },
    );
    r.on_hover_cursor(CursorIcon::PointingHand);
}

impl Drawer {
    pub fn open_updates(&mut self, ctx: &Context) {
        ctx.data_mut(|d| d.insert_temp(Id::new("settings_tab"), String::from("updates")));
        self.panel = Some(Panel::Prefs(self.prefs.clone()));
    }
}
pub fn show(
    ui: &mut Ui,
    p: &mut Prefs,
    logos: &mut engines::Logos,
    updates: &mut updates::Updates,
    changed: bool,
) -> bool {
    let id = Id::new("settings_tab");
    let mut tab = ui
        .data(|d| d.get_temp::<String>(id))
        .unwrap_or_else(|| "canvas".into());
    tabs(
        ui,
        &mut tab,
        &[
            (Icon::Monitor, "canvas", "General y lienzo"),
            (Icon::Keyboard, "keys", "Atajos de teclado"),
            (Icon::Refresh, "updates", "Actualizaciones"),
        ],
    );
    ui.data_mut(|d| d.insert_temp(id, tab.clone()));
    ui.add_space(3.);
    if tab == "updates" {
        return updates.show(ui, changed);
    }
    if tab == "canvas" {
        surface().show(ui, |ui| {
            ui.set_width(ui.available_width());
            logos.default_engine(ui, &mut p.engine);
            ui.label(
                RichText::new("Se utiliza al crear un proyecto nuevo.")
                    .small()
                    .color(MUTED),
            );
        });
        surface().show(ui, |ui| {
            toggle(
                ui,
                "Cuadrícula de puntos",
                "Muestra guías de posición en el fondo del lienzo.",
                &mut p.grid,
            );
            ui.separator();
            toggle(
                ui,
                "Ajustar al mover",
                "Alinea las tablas al soltarlas.",
                &mut p.snap,
            );
            ui.separator();
            toggle(
                ui,
                "Tipos de datos",
                "Muestra el tipo a la derecha de cada columna.",
                &mut p.types,
            );
            ui.separator();
            toggle(
                ui,
                "Minimapa",
                "Mantiene una vista general del diagrama en la esquina inferior.",
                &mut p.mini,
            );
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(RichText::new("Velocidad del zoom").font(semibold(13.5)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add(
                        Slider::new(&mut p.speed, 0.5..=2.)
                            .step_by(0.05)
                            .suffix("×"),
                    );
                });
            });
        });
    } else {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Usa una tecla o una combinación como Ctrl+S.").color(MUTED));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if secondary(ui, Icon::Refresh, "Restablecer").clicked() {
                    p.keys = Prefs::default().keys
                }
            });
        });
        ui.columns(2, |cols| {
            for (ui, indices) in cols
                .iter_mut()
                .zip([[11, 1, 0, 10, 8, 9], [2, 3, 4, 5, 6, 7]])
            {
                surface().show(ui, |ui| {
                    field_label(
                        ui,
                        if indices[0] == 11 {
                            "Proyecto y edición"
                        } else {
                            "Herramientas del lienzo"
                        },
                    );
                    for i in indices {
                        ui.horizontal(|ui| {
                            ui.label(SHORTCUTS[i].0);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.add(
                                    TextEdit::singleline(&mut p.keys[i])
                                        .id_salt(i)
                                        .font(TextStyle::Monospace)
                                        .desired_width(90.)
                                        .margin(Margin::symmetric(9, 6)),
                                );
                            });
                        });
                    }
                });
            }
        });
        if let Err(error) = normalized(&p.keys) {
            ui.colored_label(DANGER, error);
        }
    }
    false
}

#[test]
fn shortcuts_warn_before_saving() {
    let mut p = Prefs::default();
    assert!(normalized(&p.keys).is_ok());
    p.keys[1] = " ctrl+s ".into();
    let error = normalized(&p.keys).unwrap_err();
    assert!(error.contains("Abrir") && error.contains("Guardar"));
    p.keys[1] = "Ctrl+".into();
    assert!(normalized(&p.keys).is_err());
}
