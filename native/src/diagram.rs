//! Geometría común al editor, SVG, PNG y PDF.
use super::*;
use crate::canvas::{Face, ShapeItem, ShapeItem::*, W, heading, label, rect};
use std::sync::LazyLock;

impl Program {
    pub fn visual(&self) -> (Icon, Color32, &'static str) {
        match self.kind.as_str() {
            "trigger" => (Icon::Zap, GOLD, "Trigger"),
            "function" => (Icon::Function, MINT, "Función"),
            _ => (Icon::Braces, ACCENT, "Procedimiento"),
        }
    }
}

static REGULAR: LazyLock<ttf_parser::Face<'static>> =
    LazyLock::new(|| ttf_parser::Face::parse(INTER, 0).unwrap());
static BOLD: LazyLock<ttf_parser::Face<'static>> =
    LazyLock::new(|| ttf_parser::Face::parse(SEMIBOLD, 0).unwrap());

// Calcula la anchura en puntos del diagrama, antes de aplicar el zoom.
fn fitted(s: &str, width: f32, size: f32, bold: bool) -> String {
    let font = if bold { &*BOLD } else { &*REGULAR };
    let advance = |c| {
        font.glyph_index(c)
            .and_then(|id| font.glyph_hor_advance(id))
            .map_or(size, |v| size * v as f32 / font.units_per_em() as f32)
    };
    let mut total = 0.;
    let mut end = 0;
    for (i, c) in s.char_indices() {
        total += advance(c);
        if total > width {
            return format!("{}…", &s[..end]);
        }
        if total + size <= width {
            end = i + c.len_utf8()
        }
    }
    s.into()
}
fn shade(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}
fn shadow(items: &mut Vec<ShapeItem>, area: egui::Rect) {
    for (d, a) in [(5., 24), (2., 50)] {
        items.push(Rect(
            area.translate(vec2(0., d)).expand(d * 0.5),
            12.,
            Color32::from_black_alpha(a),
            Color32::TRANSPARENT,
        ));
    }
}
pub fn group(items: &mut Vec<ShapeItem>, area: egui::Rect, g: &Group) {
    let color = tint(&g.color);
    items.push(Rect(area, 16., shade(color, 17), shade(color, 155)));
    let origin = area.min + vec2(0., 23.);
    items.push(Glyph(origin + vec2(22., 0.), Icon::Layers, 17., color));
    items.push(heading(
        origin + vec2(39., 0.),
        &fitted(&g.name, area.width() - 86., 14., true),
        14.,
        color,
    ));
    items.push(Glyph(
        origin + vec2(area.width() - 21., 0.),
        Icon::Grip,
        16.,
        color,
    ));
}
pub fn table(
    items: &mut Vec<ShapeItem>,
    t: &Table,
    area: egui::Rect,
    foreign: &HashSet<&String>,
    types: bool,
    highlighted: &HashSet<&str>,
) {
    let color = tint(&t.color);
    let start = area.min;
    let border = LINE.lerp_to_gamma(color, 0.32);
    shadow(items, area);
    items.push(Rect(area, 11., CARD, border));
    let header = CARD.lerp_to_gamma(color, 0.14);
    items.push(Rect(
        rect(t.x + 1., t.y + 1., W - 2., 45.),
        10.,
        header,
        Color32::TRANSPARENT,
    ));
    items.push(Rect(
        rect(t.x + 1., t.y + 33., W - 2., 13.),
        0.,
        header,
        Color32::TRANSPARENT,
    ));
    items.push(Glyph(start + vec2(21., 24.), Icon::Table2, 18., color));
    items.push(heading(
        start + vec2(39., 24.),
        &fitted(&t.name, W - 84., 15., true),
        15.,
        TEXT,
    ));
    let count = t.cols.len().to_string();
    items.push(Rect(
        rect(area.right() - 37., t.y + 13., 26., 21.),
        6.,
        shade(BG, 115),
        Color32::TRANSPARENT,
    ));
    items.push(heading(
        start + vec2(W - 24. - count.len() as f32 * 3.6, 24.),
        &count,
        11.,
        color,
    ));
    for (i, c) in t.cols.iter().enumerate() {
        let y = row_y(t, i);
        let fk = foreign.contains(&c.id);
        let line_y = y - 16.5;
        let active = highlighted.contains(c.id.as_str());
        let accent = if fk { MINT } else { GOLD };
        if active {
            items.push(Rect(
                rect(t.x + 2., line_y + 1., W - 4., 31.),
                5.,
                CARD.lerp_to_gamma(accent, 0.24),
                Color32::TRANSPARENT,
            ));
            items.push(Rect(
                rect(t.x + 3., line_y + 4., 4., 25.),
                2.,
                accent,
                Color32::TRANSPARENT,
            ));
        }
        items.push(Path(
            vec![pos2(t.x + 1., line_y), pos2(t.x + W - 1., line_y)],
            if i == 0 { border } else { LINE },
        ));
        let mut x = t.x + 13.;
        for (show, icon, tint) in [
            (c.pk || (active && c.unique && !fk), Icon::Key, GOLD),
            (fk, Icon::Link, if active { MINT } else { BLUE }),
        ] {
            if show {
                items.push(Glyph(pos2(x + 7., y), icon, 14., tint));
                x += 20.;
            }
        }
        let mut right = area.right() - 12.;
        let nullable = !c.pk && !c.required;
        if types {
            let mut ty = c.ty.clone();
            if ty.len() > 15 {
                ty = format!("{}…", ty.chars().take(14).collect::<String>())
            }
            if nullable {
                ty.push('?')
            }
            right -= ty.chars().count() as f32 * 6.6;
            items.push(Text(
                pos2(right, y),
                ty,
                11.,
                if active { TEXT } else { MUTED },
                Face::Type,
            ));
            right -= 10.;
        }
        let name = if nullable && !types {
            format!("{}?", c.name)
        } else {
            c.name.clone()
        };
        let ink = if active {
            TEXT
        } else if c.pk {
            GOLD
        } else if fk {
            BLUE
        } else {
            TEXT
        };
        items.push(Text(
            pos2(x, y),
            fitted(&name, right - x, 13., active || fk || c.pk),
            13.,
            ink,
            if active || fk || c.pk {
                Face::Heading
            } else {
                Face::Body
            },
        ));
    }
}
pub fn row_y(t: &Table, i: usize) -> f32 {
    t.y + 63.5 + 33. * i as f32
}
pub fn program(items: &mut Vec<ShapeItem>, p: &Program) {
    let (icon, color, kind) = p.visual();
    let color = if p.enabled { color } else { MUTED };
    let area = rect(p.x, p.y, W, 110.);
    let at = area.min;
    shadow(items, area);
    items.push(Rect(
        area,
        11.,
        SURFACE.lerp_to_gamma(color, 0.055),
        LINE.lerp_to_gamma(color, 0.5),
    ));
    items.push(Rect(
        rect(p.x + 13., p.y + 11., 26., 26.),
        7.,
        shade(color, 32),
        Color32::TRANSPARENT,
    ));
    items.push(Glyph(at + vec2(26., 24.), icon, 16., color));
    items.push(heading(
        at + vec2(47., 24.),
        &kind.to_uppercase(),
        11.,
        color,
    ));
    if p.enabled {
        items.push(Rect(
            rect(p.x + W - 23., p.y + 20., 7., 7.),
            4.,
            color,
            color,
        ));
    } else {
        items.push(label(at + vec2(W - 58., 24.), "Inactiva", 11., MUTED));
    }
    items.push(heading(
        at + vec2(14., 55.),
        &fitted(&p.name, W - 28., 15., true),
        15.,
        TEXT,
    ));
    let description = if p.description.trim().is_empty() {
        &p.code
    } else {
        &p.description
    };
    let mut words = description.split_whitespace().peekable();
    for y in [78., 94.] {
        let mut line = String::new();
        while let Some(word) = words.peek() {
            let next = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if y < 90. && !line.is_empty() && fitted(&next, W - 28., 12., false) != next {
                break;
            }
            words.next();
            line = next;
            if line.len() > 100 {
                break;
            }
        }
        items.push(label(
            at + vec2(14., y),
            &fitted(&line, W - 28., 12., false),
            12.,
            MUTED,
        ));
        if words.peek().is_none() {
            break;
        }
    }
}

// Muestrea curvas cuadráticas para usar la misma trayectoria al pintar y al pulsar.
pub fn rounded(points: &[Pos2]) -> Vec<Pos2> {
    let mut clean = Vec::new();
    for &p in points {
        if clean.last() == Some(&p) {
            continue;
        }
        if clean.len() >= 2 {
            let b: Pos2 = clean[clean.len() - 1];
            let a: Pos2 = clean[clean.len() - 2];
            if (b - a).normalized().dot((p - b).normalized()) > 0.9999 {
                clean.pop();
            }
        }
        clean.push(p);
    }
    if clean.len() < 3 {
        return clean;
    }
    let mut out = vec![clean[0]];
    for triple in clean.windows(3) {
        let (a, b, c) = (triple[0], triple[1], triple[2]);
        let radius = 12_f32.min(a.distance(b) / 2.).min(b.distance(c) / 2.);
        let start = b + (a - b).normalized() * radius;
        let end = b + (c - b).normalized() * radius;
        for i in 0..=6 {
            let t = i as f32 / 6.;
            out.push(start.lerp(b, t).lerp(b.lerp(end, t), t));
        }
    }
    out.push(*clean.last().unwrap());
    out
}
pub fn dependency(items: &mut Vec<ShapeItem>, a: egui::Rect, b: egui::Rect, color: Color32) {
    let (start, end, points) = if a.top() >= b.bottom() || b.top() >= a.bottom() {
        let (start, end) = if a.top() >= b.bottom() {
            (a.center_top(), b.center_bottom())
        } else {
            (a.center_bottom(), b.center_top())
        };
        let mid = (start.y + end.y) * 0.5;
        (
            start,
            end,
            [start, pos2(start.x, mid), pos2(end.x, mid), end],
        )
    } else {
        let (start, end) = if a.left() >= b.left() {
            (a.left_center(), b.right_center())
        } else {
            (a.right_center(), b.left_center())
        };
        let mid = (start.x + end.x) * 0.5;
        (
            start,
            end,
            [start, pos2(mid, start.y), pos2(mid, end.y), end],
        )
    };
    items.push(Dependency(rounded(&points), shade(color, 200)));
    for p in [start, end] {
        items.push(Rect(rect(p.x - 4., p.y - 4., 8., 8.), 4., color, color));
    }
}
