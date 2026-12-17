use super::*;

const KEYWORDS: &str = "SELECT FROM WHERE GROUP BY ORDER HAVING AS AND OR NOT IN NULL IS TRUE FALSE BEGIN END RETURN RETURNS DECLARE IF THEN ELSE UPDATE INSERT INTO DELETE VALUES SET JOIN ON LEFT RIGHT INNER OUTER CREATE TABLE PROCEDURE FUNCTION TRIGGER NEW OLD CASE WHEN DISTINCT COUNT SUM MAX MIN AVG";

fn vocabulary(db: &Project) -> Vec<&str> {
    let dialect = match db.engine.as_str() {
        "MySQL" | "MariaDB" => "DELIMITER SIGNAL SQLSTATE CALL LIMIT",
        "SQL Server" => "TOP THROW EXEC GO PRINT INSERTED DELETED",
        "SQLite" => "RAISE ABORT LIMIT PRAGMA",
        _ => "RETURNING RAISE EXCEPTION PERFORM LANGUAGE PLPGSQL LIMIT OFFSET",
    };
    KEYWORDS
        .split_whitespace()
        .chain(dialect.split_whitespace())
        .chain(types(&db.engine).split_whitespace())
        .collect()
}
fn highlight(source: &str, words: &[&str]) -> text::LayoutJob {
    let mut job = text::LayoutJob::default();
    let mut rest = source;
    while !rest.is_empty() {
        let ch = rest.chars().next().unwrap();
        let (n, color) = if rest.starts_with("--") {
            (rest.find('\n').unwrap_or(rest.len()), MUTED)
        } else if ch == '\'' || ch == '"' {
            (rest[1..].find(ch).map_or(rest.len(), |i| i + 2), MINT)
        } else if ch.is_alphanumeric() || ch == '_' {
            let len = rest
                .find(|c: char| !c.is_alphanumeric() && c != '_')
                .unwrap_or(rest.len());
            (
                len,
                if words.iter().any(|w| w.eq_ignore_ascii_case(&rest[..len])) {
                    ACCENT
                } else if ch.is_numeric() {
                    GOLD
                } else {
                    TEXT
                },
            )
        } else {
            (ch.len_utf8(), TEXT)
        };
        job.append(
            &rest[..n],
            0.,
            TextFormat {
                font_id: FontId::monospace(14.),
                color,
                ..Default::default()
            },
        );
        rest = &rest[n..];
    }
    job
}
pub fn colored(text: &str, db: &Project) -> text::LayoutJob {
    highlight(text, &vocabulary(db))
}
pub fn editor(ui: &mut Ui, db: &Project, p: &mut Program) {
    let words = vocabulary(db);
    let mut layout = |ui: &Ui, buf: &dyn TextBuffer, width: f32| {
        let mut job = highlight(buf.as_str(), &words);
        job.wrap.max_width = width;
        ui.fonts(|f| f.layout_job(job))
    };
    let height = (ui.ctx().screen_rect().height() - 515.).clamp(144., 310.);
    let mut out = Frame::new()
        .fill(BG)
        .stroke(Stroke::new(1_f32, LINE))
        .corner_radius(9)
        .inner_margin(10)
        .show(ui, |ui| {
            ScrollArea::vertical()
                .id_salt(("code", &p.id))
                .max_height(height)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let start = ui.cursor().min;
                    let width = ui.available_width();
                    ui.horizontal_top(|ui| {
                        ui.add_space(38.);
                        let output = TextEdit::multiline(&mut p.code)
                            .id_salt(&p.id)
                            .code_editor()
                            .layouter(&mut layout)
                            .frame(false)
                            .desired_rows(8)
                            .desired_width(width - 48.)
                            .show(ui);
                        let mut n = 1;
                        let mut first = true;
                        for row in &output.galley.rows {
                            if first {
                                let y = output.galley_pos.y + row.rect().center().y;
                                ui.painter().text(
                                    pos2(start.x + 23., y),
                                    Align2::RIGHT_CENTER,
                                    n.to_string(),
                                    FontId::monospace(12.),
                                    MUTED,
                                );
                                n += 1;
                            }
                            first = row.ends_with_newline;
                        }
                        ui.painter().line_segment(
                            [
                                start + vec2(33., 0.),
                                start + vec2(33., output.response.rect.height().max(height)),
                            ],
                            Stroke::new(1_f32, LINE),
                        );
                        output
                    })
                    .inner
                })
                .inner
        })
        .inner;
    let index = out.cursor_range.map_or(0, |r| r.primary.index);
    let before = &p.code[..p
        .code
        .char_indices()
        .nth(index)
        .map_or(p.code.len(), |(i, _)| i)];
    ui.horizontal(|ui| {
        field_label(
            ui,
            &format!(
                "Línea {}   ·   Columna {}",
                before.matches('\n').count() + 1,
                before.rsplit('\n').next().unwrap_or("").chars().count() + 1
            ),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            field_label(ui, &format!("{} caracteres", p.code.chars().count()))
        });
    });
    let Some(range) = out.cursor_range else {
        return;
    };
    if !range.is_empty() {
        return;
    }
    let cursor = range.primary.index;
    let end = p
        .code
        .char_indices()
        .nth(cursor)
        .map_or(p.code.len(), |(i, _)| i);
    let prefix = p.code[..end]
        .rsplit(|c: char| !c.is_alphanumeric() && c != '_')
        .next()
        .unwrap_or("")
        .to_lowercase();
    if prefix.is_empty() {
        return;
    }
    let candidates = db
        .tables
        .iter()
        .flat_map(|t| {
            std::iter::once(t.name.as_str()).chain(t.cols.iter().map(|c| c.name.as_str()))
        })
        .chain(words);
    let mut seen = HashSet::new();
    ui.horizontal_wrapped(|ui| {
        for word in candidates
            .filter(|w| {
                w.to_lowercase().starts_with(&prefix)
                    && !w.eq_ignore_ascii_case(&prefix)
                    && seen.insert(*w)
            })
            .take(6)
        {
            if ui.small_button(word).clicked() {
                let start = p.code[..end]
                    .rfind(|c: char| !c.is_alphanumeric() && c != '_')
                    .map_or(0, |i| i + p.code[i..].chars().next().unwrap().len_utf8());
                p.code.replace_range(start..end, word);
                let pos =
                    text::CCursor::new(p.code[..start].chars().count() + word.chars().count());
                out.state
                    .cursor
                    .set_char_range(Some(text::CCursorRange::one(pos)));
                out.state.store(ui.ctx(), out.response.id);
                out.response.request_focus();
                break;
            }
        }
    });
}
#[test]
fn preserves_sql() {
    let source = "SELECT 'México', ítem -- ejemplo\nFROM artículos;";
    let job = highlight(source, &["SELECT", "FROM"]);
    assert_eq!(job.text, source);
    assert_eq!(job.sections[0].format.color, ACCENT);
}
