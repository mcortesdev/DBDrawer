use super::*;
use std::collections::HashMap;
pub const W: f32 = 238.;
pub enum Drag {
    Pan,
    Move(Project),
    Box(Pos2),
    Connect(String, Pos2),
    Edge(usize, Project),
}
#[derive(Clone, Copy)]
pub enum Face {
    Body,
    Heading,
    Type,
}
impl Face {
    fn font(self, size: f32) -> FontId {
        match self {
            Self::Body => FontId::proportional(size),
            Self::Heading => semibold(size),
            Self::Type => FontId::monospace(size),
        }
    }
}
pub enum ShapeItem {
    Rect(Rect, f32, Color32, Color32),
    Text(Pos2, String, f32, Color32, Face),
    Path(Vec<Pos2>, Color32),
    Relation(usize, Color32),
    Dependency(Vec<Pos2>, Color32),
    Glyph(Pos2, Icon, f32, Color32),
}
pub struct Scene {
    pub items: Vec<ShapeItem>,
    pub cards: Vec<(String, Rect)>,
    pub ports: Vec<(String, Pos2)>,
    pub routes: Vec<(usize, Vec<Pos2>)>,
    pub groups: Vec<(String, Rect)>,
    pub bounds: Rect,
}
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
pub fn label(p: Pos2, name: &str, size: f32, c: Color32) -> ShapeItem {
    ShapeItem::Text(p, name.into(), size, c, Face::Body)
}
pub fn heading(p: Pos2, name: &str, size: f32, c: Color32) -> ShapeItem {
    ShapeItem::Text(p, name.into(), size, c, Face::Heading)
}
impl Project {
    pub fn scene(&self, types: bool, code: bool) -> Scene {
        use ShapeItem::*;
        let mut items = vec![];
        let mut cards = vec![];
        let mut ports = vec![];
        let mut routes = vec![];
        let mut groups = vec![];
        let mut fields = HashMap::new();
        let mut positions = HashMap::new();
        let mut bounds = egui::Rect::NOTHING;
        for t in &self.tables {
            let r = rect(t.x, t.y, W, t.height());
            positions.insert(&t.id, r);
            cards.push((t.id.clone(), r));
            bounds = bounds.union(r);
            for (i, c) in t.cols.iter().enumerate() {
                let y = diagram::row_y(t, i);
                fields.insert(&c.id, (t.x, y, tint(&t.color)));
                for x in [t.x, t.x + W] {
                    ports.push((c.id.clone(), pos2(x, y)));
                }
            }
        }
        for g in &self.groups {
            let mut area = egui::Rect::NOTHING;
            for id in &g.members {
                if let Some(r) = positions.get(id) {
                    area = area.union(*r)
                }
            }
            if !area.is_positive() {
                continue;
            }
            area = area.expand2(vec2(31., 22.));
            area.min.y -= 26.;
            bounds = bounds.union(area);
            diagram::group(&mut items, area, g);
            groups.push((g.id.clone(), area));
        }
        let leftmost = self
            .tables
            .iter()
            .map(|t| t.x)
            .fold(f32::INFINITY, f32::min);
        for (i, r) in self.refs.iter().enumerate() {
            let (Some(&(x, y, _)), Some(&(u, v, color))) = (fields.get(&r.from), fields.get(&r.to))
            else {
                continue;
            };
            let direction = if x == u && x == leftmost {
                -1.
            } else if x <= u {
                1.
            } else {
                -1.
            };
            let same = (x - u).abs() < W + 58.;
            let ax = if direction > 0. { x + W } else { x };
            let bx = if same {
                if direction > 0. { u + W } else { u }
            } else if direction > 0. {
                u
            } else {
                u + W
            };
            let off = |key: &str| r.offset.get(key).copied().unwrap_or_default();
            let mid = if same {
                ax + direction * 45.
            } else {
                (ax + bx) / 2.
            } + off("center");
            let ya = y + off("first");
            let yb = v + off("last");
            let l = ax + direction * (24. + off("left"));
            let h = bx + direction * (if same { 1. } else { -1. }) * (24. + off("right"));
            let points = vec![
                pos2(ax, y),
                pos2(l, y),
                pos2(l, ya),
                pos2(mid, ya),
                pos2(mid, yb),
                pos2(h, yb),
                pos2(h, v),
                pos2(bx, v),
            ];
            for point in &points {
                bounds.extend_with(*point)
            }
            let path = diagram::rounded(&points);
            if path.len() > 1 {
                items.push(Relation(routes.len(), color));
                routes.push((i, path));
            }
        }
        if code {
            for p in &self.programs {
                let area = rect(p.x, p.y, W, 110.);
                bounds = bounds.union(area);
                cards.push((p.id.clone(), area));
                let col = if p.enabled { p.visual().1 } else { MUTED };
                let tokens: HashSet<_> = p
                    .code
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .map(str::to_lowercase)
                    .collect();
                for t in &self.tables {
                    if t.id == p.table_id || tokens.contains(&t.name.to_lowercase()) {
                        diagram::dependency(&mut items, area, positions[&t.id], col);
                    }
                }
            }
        }
        let foreign_keys: HashSet<_> = self.refs.iter().map(|r| &r.from).collect();
        for t in &self.tables {
            diagram::table(&mut items, t, positions[&t.id], &foreign_keys, types);
        }
        if code {
            for p in &self.programs {
                diagram::program(&mut items, p);
            }
        }
        Scene {
            items,
            cards,
            ports,
            routes,
            groups,
            bounds,
        }
    }
}
pub fn markers(points: &[Pos2], kind: &str) -> [(Pos2, &'static str); 2] {
    let a = points[0];
    let b = points[points.len() - 1];
    let dir = |start: Pos2, next: Pos2| if next.x >= start.x { 1. } else { -1. };
    [
        (
            a + vec2(dir(a, points[1]) * 16., 0.),
            if kind == "1:1" { "1" } else { "N" },
        ),
        (b + vec2(dir(b, points[points.len() - 2]) * 16., 0.), "1"),
    ]
}
impl Scene {
    fn port(&self, p: Pos2, radius: f32) -> Option<&String> {
        self.ports
            .iter()
            .filter(|(_, at)| at.distance(p) < radius)
            .min_by(|a, b| a.1.distance_sq(p).total_cmp(&b.1.distance_sq(p)))
            .map(|(id, _)| id)
    }
    fn edge(&self, p: Pos2, radius: f32) -> Option<usize> {
        self.routes
            .iter()
            .filter_map(|(id, points)| {
                let dist = points
                    .windows(2)
                    .map(|seg| {
                        let v = seg[1] - seg[0];
                        let t = ((p - seg[0]).dot(v) / v.length_sq().max(0.0001)).clamp(0., 1.);
                        (seg[0] + t * v).distance(p)
                    })
                    .fold(f32::INFINITY, f32::min);
                (dist <= radius).then_some((*id, dist))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|v| v.0)
    }
}
impl Drawer {
    pub fn canvas(&mut self, ctx: &Context) {
        CentralPanel::default()
            .frame(Frame::new().fill(BG))
            .show(ctx, |ui| {
                let (area, resp) =
                    ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
                self.floating_tools(ctx, area);
                let paint = ui.painter_at(area);
                let mut viewport = area;
                viewport.max.y -= 64.;
                let scene = self.db.scene(self.prefs.types, self.show_code);
                let bounds = scene.bounds;
                if self.fit {
                    self.fit = false;
                    if bounds.is_positive() {
                        self.zoom = ((area.width() - 100.) / bounds.width())
                            .min((viewport.height() - 76.) / bounds.height())
                            .clamp(0.03, 1.15);
                        self.pan = -bounds.center().to_vec2() * self.zoom;
                    } else {
                        self.pan = Vec2::ZERO;
                        self.zoom = 1.
                    }
                }
                let mouse = resp
                    .hover_pos()
                    .or_else(|| resp.interact_pointer_pos())
                    .unwrap_or(viewport.center());
                if resp.hovered() {
                    let scroll = ui.input(|s| s.smooth_scroll_delta.y);
                    if scroll != 0. {
                        let prev = self.zoom;
                        self.zoom =
                            (prev * (scroll * 0.0025 * self.prefs.speed).exp()).clamp(0.03, 3.);
                        self.pan += (mouse - viewport.center() - self.pan) * (1. - self.zoom / prev)
                    }
                }
                let z = self.zoom;
                let origin = viewport.center() + self.pan;
                let view = |p: Pos2| origin + p.to_vec2() * z;
                let to_rect = |r: Rect| Rect::from_min_max(view(r.min), view(r.max));
                let world = |p: Pos2| ((p - origin) / z).to_pos2();
                if self.prefs.grid {
                    let pitch = (19. * z).max(12.);
                    let mut x = area.left() + (origin.x - area.left()).rem_euclid(pitch);
                    while x < area.right() {
                        let mut y = area.top() + (origin.y - area.top()).rem_euclid(pitch);
                        while y < area.bottom() {
                            paint.circle_filled(pos2(x, y), 0.8, Color32::from_gray(55));
                            y += pitch
                        }
                        x += pitch
                    }
                }
                if scene.cards.is_empty() {
                    paint.text(
                        viewport.center(),
                        Align2::CENTER_CENTER,
                        "Agrega una tabla para comenzar",
                        FontId::proportional(20.),
                        Color32::GRAY,
                    );
                }
                let pointer = world(mouse);
                let hovered = if let Some(Drag::Edge(i, _)) = &self.drag {
                    Some(*i)
                } else if resp.hovered()
                    && !self.hand
                    && self.panel.is_none()
                    && !scene.cards.iter().any(|(_, r)| r.contains(pointer))
                {
                    scene.edge(pointer, 7. / z)
                } else {
                    None
                };
                if let Some(i) = hovered {
                    ctx.set_cursor_icon(CursorIcon::Grab);
                    let Some(link) = self.db.refs.get(i) else {
                        self.drag = None;
                        return;
                    };
                    if let (Some((a, c)), Some((b, d))) =
                        (self.db.column(&link.from), self.db.column(&link.to))
                    {
                        resp.clone().on_hover_text(format!(
                            "{}.{}  →  {}.{}   ·   {}\nClic para editar o arrastra para mover",
                            a.name, c.name, b.name, d.name, link.kind
                        ));
                    }
                }
                if resp.hovered() && self.drag.is_none() && self.panel.is_none() && !self.hand {
                    if let Some((id, r)) =
                        scene.cards.iter().rev().find(|(_, r)| r.contains(pointer))
                    {
                        if let Some(table) = self.db.tables.iter().find(|t| &t.id == id) {
                            if pointer.y < r.top() + 47. {
                                resp.clone().on_hover_text(format!(
                                    "{}  ·  {} columnas",
                                    table.name,
                                    table.cols.len()
                                ));
                            } else if let Some(field) =
                                table.cols.get(((pointer.y - r.top() - 47.) / 33.) as usize)
                            {
                                let mut tip =
                                    format!("{}.{}  ·  {}", table.name, field.name, field.ty);
                                if field.pk {
                                    tip.push_str("\nClave primaria")
                                }
                                if let Some((t, c)) = self
                                    .db
                                    .refs
                                    .iter()
                                    .find(|r| r.from == field.id)
                                    .and_then(|r| self.db.column(&r.to))
                                {
                                    tip.push_str(&format!(
                                        "\nClave foránea → {}.{}",
                                        t.name, c.name
                                    ))
                                }
                                resp.clone().on_hover_text(tip);
                            }
                        } else if let Some(p) = self.db.programs.iter().find(|p| &p.id == id) {
                            resp.clone().on_hover_text(
                                format!("{}  ·  {}\n{}", p.visual().2, p.name, p.description)
                                    .trim_end(),
                            );
                        }
                    }
                }
                for item in &scene.items {
                    match item {
                        ShapeItem::Rect(r, rad, c, b) => {
                            let rect = to_rect(*r);
                            if rect.intersects(area) {
                                paint.rect(
                                    rect,
                                    (*rad * z) as u8,
                                    *c,
                                    Stroke::new(1_f32, *b),
                                    StrokeKind::Inside,
                                );
                            }
                        }
                        ShapeItem::Text(p, s, size, c, face) => {
                            let at = view(*p);
                            if size * z >= 4. && area.expand(300. * z).contains(at) {
                                paint.text(at, Align2::LEFT_CENTER, s, face.font(size * z), *c);
                            }
                        }
                        ShapeItem::Path(pts, c) => {
                            paint.add(Shape::line(
                                pts.iter().copied().map(view).collect(),
                                Stroke::new(z.max(0.55), *c),
                            ));
                        }
                        ShapeItem::Glyph(pos, icon, size, c) => {
                            if area.expand(32.).contains(view(*pos)) && size * z >= 4. {
                                icon.paint(ui, view(*pos), size * z, *c);
                            }
                        }
                        ShapeItem::Dependency(points, c) => {
                            let points = points.iter().copied().map(view).collect::<Vec<_>>();
                            let length =
                                points.windows(2).map(|s| s[0].distance(s[1])).sum::<f32>();
                            let unit = z.max(0.65).max(length / 6000.);
                            paint.extend(Shape::dashed_line(
                                &points,
                                Stroke::new((1.65 * z).max(1.), *c),
                                6. * unit,
                                4. * unit,
                            ));
                        }
                        ShapeItem::Relation(index, c) => {
                            let (id, points) = &scene.routes[*index];
                            let hot = hovered == Some(*id);
                            let color = if hot { ACCENT } else { *c };
                            let pts: Vec<_> = points.iter().copied().map(view).collect();
                            if hot {
                                paint.add(Shape::line(
                                    pts.clone(),
                                    Stroke::new(8_f32, color.gamma_multiply(0.23)),
                                ));
                            }
                            paint.add(Shape::line(
                                pts,
                                Stroke::new((1.8 * z).max(1.2) + if hot { 1. } else { 0. }, color),
                            ));
                            for (at, s) in markers(points, &self.db.refs[*id].kind) {
                                let r = (9. * z).max(5.5);
                                paint.circle(view(at), r, SURFACE, Stroke::new(1.25_f32, color));
                                paint.text(
                                    view(at),
                                    Align2::CENTER_CENTER,
                                    s,
                                    semibold((11. * z).max(7.)),
                                    color,
                                );
                            }
                        }
                    }
                }
                let hit = |p: Pos2| {
                    scene
                        .cards
                        .iter()
                        .rev()
                        .find(|(_, r)| r.contains(p))
                        .map(|(id, _)| id.clone())
                };
                let group = |p: Pos2| {
                    scene
                        .groups
                        .iter()
                        .find(|(_, r)| r.contains(p) && p.y < r.top() + 40.)
                        .map(|(id, _)| id.clone())
                };
                for (id, r) in &scene.cards {
                    if self.selected.contains(id) {
                        paint.rect_stroke(
                            to_rect(*r).expand(2.),
                            8,
                            Stroke::new(2_f32, ACCENT),
                            StrokeKind::Outside,
                        );
                    }
                    if !self.hand && resp.hovered() && to_rect(*r).expand(12.).contains(mouse) {
                        for (_, at) in scene
                            .ports
                            .iter()
                            .filter(|(_, at)| r.expand(1.).contains(*at))
                        {
                            let hot = view(*at).distance(mouse) < 8.;
                            let radius = (5. * z).clamp(2.5, 5.);
                            paint.circle(
                                view(*at),
                                if hot { radius + 1.5 } else { radius },
                                if hot { TEXT } else { ACCENT },
                                Stroke::new(1.5_f32, BG),
                            );
                        }
                    }
                }
                if self.prefs.mini && bounds.is_positive() {
                    let map = Rect::from_min_size(
                        area.max - vec2(151., 101. + toolbar::map_lift(area.width())),
                        vec2(140., 90.),
                    );
                    paint.rect(
                        map,
                        8,
                        SURFACE,
                        Stroke::new(1_f32, LINE),
                        StrokeKind::Inside,
                    );
                    let ratio = (130. / bounds.width()).min(80. / bounds.height());
                    let mini = |p: Pos2| map.center() + (p - bounds.center()) * ratio;
                    for (i, (_, r)) in scene.cards.iter().enumerate() {
                        let tint = if let Some(t) = self.db.tables.get(i) {
                            tint(&t.color)
                        } else {
                            self.db.programs[i - self.db.tables.len()].visual().1
                        };
                        paint.rect_filled(
                            Rect::from_min_max(mini(r.min), mini(r.max)),
                            1,
                            SURFACE.lerp_to_gamma(tint, 0.57),
                        );
                    }
                    paint.rect_stroke(
                        Rect::from_min_max(mini(world(area.min)), mini(world(area.max)))
                            .intersect(map),
                        3,
                        Stroke::new(1_f32, ACCENT),
                        StrokeKind::Inside,
                    );
                    if resp.clicked() && map.contains(mouse) {
                        self.pan =
                            -(bounds.center().to_vec2() + (mouse - map.center()) / ratio) * z;
                        return;
                    }
                }
                if self.panel.is_some() {
                    return;
                }
                if resp.double_clicked() || resp.secondary_clicked() {
                    if let Some(id) = hit(pointer) {
                        if let Some(t) = self.db.tables.iter().find(|t| t.id == id) {
                            self.edit_table(Some(t.clone()))
                        } else if let Some(p) = self.db.programs.iter().find(|p| p.id == id) {
                            self.program(Some(p.clone()))
                        }
                    } else if let Some(id) = group(pointer) {
                        self.group(self.db.groups.iter().find(|g| g.id == id).cloned())
                    } else if let Some(i) = scene.edge(pointer, 7. / z) {
                        self.panel = Some(Panel::Relation(self.db.refs[i].clone()))
                    }
                } else if resp.clicked() {
                    if let Some(id) = hit(pointer) {
                        if !ui.input(|s| s.modifiers.shift || s.modifiers.command) {
                            self.selected.clear()
                        }
                        if !self.selected.insert(id.clone()) {
                            self.selected.remove(&id);
                        }
                    } else if let Some(i) = scene.edge(pointer, 7. / z) {
                        self.panel = Some(Panel::Relation(self.db.refs[i].clone()))
                    } else {
                        self.selected.clear()
                    }
                }
                if resp.drag_started() {
                    let start = world(ui.input(|s| s.pointer.press_origin()).unwrap_or(mouse));
                    let drag = if self.hand || resp.dragged_by(PointerButton::Middle) {
                        Drag::Pan
                    } else if let Some(id) = scene.port(start, 8. / z) {
                        Drag::Connect(id.clone(), start)
                    } else if let Some(id) = hit(start) {
                        if !self.selected.contains(&id) {
                            self.selected = HashSet::from([id])
                        }
                        Drag::Move(self.db.clone())
                    } else if let Some(id) = group(start) {
                        self.selected = self
                            .db
                            .groups
                            .iter()
                            .find(|g| g.id == id)
                            .unwrap()
                            .members
                            .iter()
                            .cloned()
                            .collect();
                        Drag::Move(self.db.clone())
                    } else if let Some(i) = scene.edge(start, 7. / z) {
                        Drag::Edge(i, self.db.clone())
                    } else {
                        Drag::Box(start)
                    };
                    self.drag = Some(drag)
                }
                let delta = resp.drag_delta() / z;
                match self.drag.as_ref() {
                    Some(Drag::Pan) => self.pan += resp.drag_delta(),
                    Some(Drag::Move(_)) => {
                        for t in &mut self.db.tables {
                            if self.selected.contains(&t.id) {
                                t.x += delta.x;
                                t.y += delta.y
                            }
                        }
                        for p in &mut self.db.programs {
                            if self.selected.contains(&p.id) {
                                p.x += delta.x;
                                p.y += delta.y
                            }
                        }
                    }
                    Some(Drag::Edge(i, _)) => {
                        if let Some(r) = self.db.refs.get_mut(*i) {
                            for (k, d) in
                                [("center", delta.x), ("first", delta.y), ("last", delta.y)]
                            {
                                *r.offset.entry(k.into()).or_default() += d
                            }
                        }
                    }
                    Some(Drag::Box(at)) => {
                        let rect = Rect::from_two_pos(*at, pointer);
                        paint.rect(
                            to_rect(rect),
                            3,
                            ACCENT.gamma_multiply(0.12),
                            Stroke::new(1_f32, ACCENT),
                            StrokeKind::Inside,
                        );
                        self.selected = scene
                            .cards
                            .iter()
                            .filter(|(_, r)| rect.intersects(*r))
                            .map(|(id, _)| id.clone())
                            .collect();
                    }
                    Some(Drag::Connect(_, at)) => {
                        paint.line_segment([view(*at), mouse], Stroke::new(2_f32, ACCENT));
                    }
                    None => {}
                }
                if resp.drag_stopped() {
                    match self.drag.take() {
                        Some(Drag::Move(old)) => {
                            if self.prefs.snap {
                                for t in &mut self.db.tables {
                                    if self.selected.contains(&t.id) {
                                        t.x = (t.x / 17.).round() * 17.;
                                        t.y = (t.y / 17.).round() * 17.
                                    }
                                }
                            }
                            self.commit(old)
                        }
                        Some(Drag::Edge(_, old)) => self.commit(old),
                        Some(Drag::Connect(from, _)) => {
                            if let Some(to) = scene.port(pointer, 13. / z) {
                                self.link(&from, to)
                            }
                        }
                        _ => {}
                    }
                }
            });
    }
}

#[test]
fn curved_links_follow_ports_and_saved_offsets() {
    let mut db = Project::parse(include_str!("../tienda_online.dbdrawer")).unwrap();
    let before = db.scene(true, true);
    assert_eq!(before.groups.len(), 3);
    for (id, points) in &before.routes {
        let link = &db.refs[*id];
        for (column, point) in [
            (&link.from, points.first().unwrap()),
            (&link.to, points.last().unwrap()),
        ] {
            assert_eq!(before.port(*point, 0.1), Some(column));
        }
        let curve = points
            .windows(2)
            .find(|p| p[0].x != p[1].x && p[0].y != p[1].y)
            .unwrap();
        assert_eq!(before.edge(curve[0].lerp(curve[1], 0.5), 0.05), Some(*id));
        assert_eq!(markers(points, "1:1").map(|m| m.1), ["1", "1"]);
        assert_eq!(markers(points, "1:N").map(|m| m.1), ["N", "1"]);
    }
    db.refs[0].offset.insert("first".into(), 15.);
    let after = db.scene(false, false);
    let a = &before.routes[0].1;
    let b = &after.routes[0].1;
    assert_ne!(a, b);
    assert_eq!(a.first(), b.first());
    assert_eq!(a.last(), b.last());
    assert!(!after.items.iter().any(|i| matches!(
        i,
        ShapeItem::Dependency(..) | ShapeItem::Text(_, _, _, _, Face::Type)
    )));
}
