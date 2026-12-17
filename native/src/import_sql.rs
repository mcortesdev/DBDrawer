use super::*;
use crate::model::Link;
use sqlparser::{
    ast::{
        AlterTableOperation, ColumnDef, ColumnOption, Ident, ObjectName, Statement, TableConstraint,
    },
    dialect::{Dialect, MsSqlDialect, MySqlDialect, PostgreSqlDialect, SQLiteDialect},
    parser::Parser,
    tokenizer::{Token, TokenWithSpan, Tokenizer},
};
use std::{collections::HashMap, io::Read};

const LIMIT: usize = 2 * 1024 * 1024;

fn count(n: usize, singular: &str, plural: &str) -> String {
    format!("{n} {}", if n == 1 { singular } else { plural })
}

#[derive(Clone)]
struct Preview {
    project: Project,
    warnings: Vec<String>,
}

#[derive(Clone)]
pub struct Import {
    engine: String,
    name: String,
    source: String,
    preview: Option<Preview>,
    error: String,
}

impl Import {
    pub fn new(engine: &str) -> Self {
        Self {
            engine: engine.into(),
            name: "mi_base".into(),
            source: String::new(),
            preview: None,
            error: String::new(),
        }
    }
    #[cfg(test)]
    pub fn warning_count(&self) -> usize {
        assert!(self.error.is_empty(), "{}", self.error);
        self.preview.as_ref().unwrap().warnings.len()
    }
    pub fn ready(&self) -> bool {
        self.preview.is_some()
    }
    pub fn finish(self) -> Result<Project, String> {
        self.preview
            .map(|p| p.project)
            .ok_or_else(|| "Analiza el SQL antes de importar.".into())
    }
    pub(crate) fn file(&mut self, path: &Path) -> Result<(), String> {
        let mut text = String::new();
        fs::File::open(path)
            .map_err(err)?
            .take(LIMIT as u64 + 1)
            .read_to_string(&mut text)
            .map_err(|_| "No se pudo leer el archivo. Usa texto UTF-8.")?;
        if text.len() > LIMIT {
            return Err("El archivo supera los 2 MiB.".into());
        }
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
            let mut name = stem.replace(|c: char| !c.is_ascii_alphanumeric(), "_");
            if !name.is_empty() {
                if name.as_bytes()[0].is_ascii_digit() {
                    name.insert(0, '_')
                }
                self.name = name;
            }
        }
        self.source = text;
        Ok(())
    }
    pub fn analyze(&mut self) {
        self.error.clear();
        match parse(&self.source, &self.name, &self.engine) {
            Ok(preview) => self.preview = Some(preview),
            Err(e) => self.error = e,
        }
    }
    pub fn ui(&mut self, ui: &mut Ui) {
        if let Some(p) = &self.preview {
            ui.horizontal(|ui| {
                ui.add_sized(
                    [245., 24.],
                    Label::new(RichText::new(&self.name).font(semibold(16.))).truncate(),
                );
                badge(ui, &self.engine, MINT);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    badge(
                        ui,
                        &count(p.project.refs.len(), "relación", "relaciones"),
                        BLUE,
                    );
                    badge(
                        ui,
                        &count(p.project.tables.len(), "tabla", "tablas"),
                        ACCENT,
                    );
                });
            });
            ui.label("Se abrirá un proyecto nuevo sin guardar. El archivo original se conservará.");
            if !p.warnings.is_empty() {
                ui.collapsing(
                    RichText::new(count(p.warnings.len(), "aviso", "avisos")).color(GOLD),
                    |ui| {
                        for w in &p.warnings {
                            ui.colored_label(GOLD, w);
                        }
                    },
                );
            }
            surface().show(ui, |ui| {
                ui.set_width(ui.available_width());
                for t in &p.project.tables {
                    ui.horizontal(|ui| {
                        ui.label(Icon::Table2.text(16.).color(tint(&t.color)));
                        ui.label(RichText::new(&t.name).font(semibold(14.)));
                        ui.label(
                            RichText::new(count(t.cols.len(), "columna", "columnas")).color(MUTED),
                        );
                    });
                    ui.add(
                        Label::new(
                            RichText::new(
                                t.cols
                                    .iter()
                                    .map(|c| {
                                        format!(
                                            "{} {}{}{}",
                                            c.name,
                                            c.ty,
                                            if c.required { "" } else { "?" },
                                            if c.pk {
                                                " · PK"
                                            } else if c.unique {
                                                " · UNIQUE"
                                            } else {
                                                ""
                                            }
                                        )
                                    })
                                    .collect::<Vec<_>>()
                                    .join("    "),
                            )
                            .monospace()
                            .color(MUTED),
                        )
                        .wrap(),
                    );
                }
                if !p.project.refs.is_empty() {
                    ui.separator();
                    field_label(ui, "Relaciones detectadas");
                    let names: HashMap<_, _> = p
                        .project
                        .tables
                        .iter()
                        .flat_map(|t| {
                            t.cols
                                .iter()
                                .map(move |c| (&c.id, format!("{}.{}", t.name, c.name)))
                        })
                        .collect();
                    for r in &p.project.refs {
                        ui.horizontal_wrapped(|ui| {
                            badge(ui, &r.kind, BLUE);
                            ui.monospace(&names[&r.from]);
                            ui.label(Icon::ChevronRight.text(14.).color(MUTED));
                            ui.monospace(&names[&r.to]);
                        });
                    }
                }
            });
            if secondary(ui, Icon::ArrowLeft, "Editar SQL").clicked() {
                self.preview = None
            }
            return;
        }
        ui.horizontal(|ui| {
            field_label(ui, "Proyecto");
            ui.add(
                TextEdit::singleline(&mut self.name)
                    .desired_width(210.)
                    .margin(Margin::same(7)),
            );
            field_label(ui, "Motor");
            ComboBox::from_id_salt("sql_engine")
                .width(127.)
                .selected_text(&self.engine)
                .show_ui(ui, |ui| {
                    for engine in ENGINES {
                        ui.selectable_value(&mut self.engine, engine.into(), engine);
                    }
                });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if secondary(ui, Icon::FolderOpen, "Abrir archivo .sql").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("SQL", &["sql"])
                        .pick_file()
                    {
                        self.error = self.file(&path).err().unwrap_or_default();
                    }
                }
            });
        });
        ui.label(RichText::new("Pega el esquema o abre un archivo UTF-8 de hasta 2 MiB. Las sentencias no se ejecutan.").color(MUTED));
        let height = (ui.ctx().screen_rect().height() - 405.).clamp(145., 360.);
        Frame::new().fill(BG).stroke(Stroke::new(1_f32, LINE)).corner_radius(9).inner_margin(12).show(ui, |ui| {
            ScrollArea::vertical().id_salt("ddl").max_height(height).auto_shrink([false, false]).show(ui, |ui| {
                let width = ui.available_width();
                ui.add_sized(
                    [width, height],
                    TextEdit::multiline(&mut self.source)
                        .code_editor()
                        .frame(false)
                        .desired_width(width)
                        .hint_text("CREATE TABLE clientes (\n    id INT PRIMARY KEY,\n    nombre VARCHAR(100) NOT NULL\n);"),
                );
            });
        });
        ui.label(
            RichText::new("Se importan tablas, columnas, claves y restricciones UNIQUE. MySQL y MariaDB conservan índices, AUTO_INCREMENT y opciones de almacenamiento. Se omiten datos, valores predeterminados y rutinas.")
                .small()
                .color(MUTED),
        );
        if !self.error.is_empty() {
            ui.add(Label::new(RichText::new(&self.error).color(DANGER)).wrap());
        }
    }
}

fn last(name: &ObjectName) -> String {
    name.0.last().unwrap().value.clone()
}
fn single(cols: &[Ident]) -> Option<String> {
    match cols {
        [id] => Some(id.value.clone()),
        _ => None,
    }
}
struct Foreign {
    table: String,
    column: String,
    target: String,
    key: Option<String>,
}
#[derive(Default)]
struct Schema {
    tables: Vec<Table>,
    indexes: HashMap<String, usize>,
    foreign: Vec<Foreign>,
    warnings: Vec<String>,
}

fn auto_increment(option: &ColumnOption) -> bool {
    matches!(option,ColumnOption::DialectSpecific(tokens) if tokens.iter().any(|t|word(t,"AUTO_INCREMENT")))
}
fn index_method(
    ty: Option<sqlparser::ast::IndexType>,
    options: Vec<sqlparser::ast::IndexOption>,
) -> Option<String> {
    ty.or_else(|| {
        options.into_iter().find_map(|o| match o {
            sqlparser::ast::IndexOption::Using(method) => Some(method),
            _ => None,
        })
    })
    .map(|m| m.to_string())
}
fn add_index(
    t: &mut Table,
    ids: Vec<Ident>,
    name: Option<Ident>,
    unique: bool,
    method: Option<String>,
) -> Result<(), String> {
    let mut columns = vec![];
    for id in ids {
        let col = t
            .cols
            .iter_mut()
            .find(|c| c.name.eq_ignore_ascii_case(&id.value))
            .ok_or_else(|| format!("No existe la columna {}.{id}.", t.name))?;
        columns.push(col.id.clone());
    }
    if unique && columns.len() == 1 {
        t.cols
            .iter_mut()
            .find(|c| c.id == columns[0])
            .unwrap()
            .unique = true;
    }
    t.indexes.push(SqlIndex {
        name: name.map(|i| i.value),
        columns,
        unique,
        method,
    });
    Ok(())
}
impl Schema {
    fn index(&self, table: &str) -> Result<usize, String> {
        self.indexes
            .get(&table.to_ascii_lowercase())
            .copied()
            .ok_or_else(|| format!("Falta la definición de la tabla {table}."))
    }
    fn column(&mut self, idx: usize, def: ColumnDef) {
        let table = &mut self.tables[idx];
        let mut ty = type_name(&def.data_type);
        if ty.is_empty() {
            ty = "blob".into()
        }
        ty = match ty.as_str() {
            "double precision" => "float8".into(),
            "character varying" => "varchar".into(),
            "timestamp without time zone" => "timestamp".into(),
            "timestamp with time zone" => "timestamptz".into(),
            _ if ty.starts_with("character varying(") => {
                ty.replacen("character varying(", "varchar(", 1)
            }
            _ => ty,
        };
        let mut col = Column::new(&def.name.value, &ty, false);
        for option in def.options {
            if auto_increment(&option.option) {
                col.auto_increment = true;
            }
            match option.option {
                ColumnOption::NotNull => col.required = true,
                ColumnOption::Unique {
                    is_primary: true, ..
                } => {
                    col.pk = true;
                    col.required = true;
                }
                ColumnOption::Unique { .. } => col.unique = true,
                ColumnOption::ForeignKey {
                    foreign_table,
                    referred_columns,
                    ..
                } => {
                    if referred_columns.len() > 1 {
                        self.warnings.push(format!(
                            "{}.{} · Se omitió una referencia compuesta.",
                            table.name, col.name
                        ));
                        continue;
                    }
                    self.foreign.push(Foreign {
                        table: table.name.clone(),
                        column: col.name.clone(),
                        target: last(&foreign_table),
                        key: single(&referred_columns),
                    });
                }
                _ => {}
            }
        }
        table.cols.push(col)
    }
    fn constraint(&mut self, i: usize, c: TableConstraint) -> Result<(), String> {
        let t = &mut self.tables[i];
        match c {
            TableConstraint::PrimaryKey {
                columns,
                index_type,
                index_options,
                ..
            } => {
                t.storage.primary_method = index_method(index_type, index_options);
                for id in columns {
                    let col = t
                        .cols
                        .iter_mut()
                        .find(|col| col.name.eq_ignore_ascii_case(&id.value))
                        .ok_or_else(|| format!("No existe la columna {}.{id}.", t.name))?;
                    col.pk = true;
                    col.required = true;
                }
            }
            TableConstraint::Unique {
                columns,
                name,
                index_name,
                index_type,
                index_options,
                ..
            } => add_index(
                t,
                columns,
                index_name.or(name),
                true,
                index_method(index_type, index_options),
            )?,
            TableConstraint::Index {
                columns,
                name,
                index_type,
                ..
            } => add_index(t, columns, name, false, index_type.map(|m| m.to_string()))?,
            TableConstraint::ForeignKey {
                columns,
                foreign_table,
                referred_columns,
                ..
            } => {
                if let Some(column) = single(&columns).filter(|_| referred_columns.len() <= 1) {
                    self.foreign.push(Foreign {
                        table: t.name.clone(),
                        column,
                        target: last(&foreign_table),
                        key: single(&referred_columns),
                    });
                } else {
                    self.warnings.push(format!(
                        "{} · Se omitió una clave foránea compuesta.",
                        t.name
                    ));
                }
            }
            _ => {}
        }
        Ok(())
    }
    fn finish(mut self, name: &str, engine: &str) -> Result<Preview, String> {
        if self.tables.is_empty() {
            return Err("No se encontró ninguna sentencia CREATE TABLE con columnas.".into());
        }
        let mut db = Project::new(name, engine);
        db.tables = std::mem::take(&mut self.tables);
        db.validate()?;
        let mut linked = HashSet::new();
        for fk in &self.foreign {
            let t = &db.tables[self.index(&fk.table)?];
            let src = t
                .cols
                .iter()
                .find(|c| c.name.eq_ignore_ascii_case(&fk.column));
            let dst = self.index(&fk.target).ok().and_then(|i| {
                let target = &db.tables[i];
                target.cols.iter().find(|c| match &fk.key {
                    Some(k) => target.candidate(c) && c.name.eq_ignore_ascii_case(k),
                    None => target.simple(c),
                })
            });
            if let (Some(a), Some(b)) = (src, dst) {
                if a.id != b.id && a.compatible_key(b) && linked.insert(a.id.clone()) {
                    let unique = t.candidate(a);
                    db.refs.push(Link {
                        id: uid(),
                        from: a.id.clone(),
                        to: b.id.clone(),
                        kind: if unique { "1:1" } else { "1:N" }.into(),
                        ..Default::default()
                    });
                    continue;
                }
            }
            self.warnings.push(format!(
                "Se omitió {}.{} → {}. Revisa la clave primaria o única, los tipos y las referencias duplicadas.",
                fk.table, fk.column, fk.target
            ));
        }
        db.validate()?;
        db.arrange();
        Ok(Preview {
            project: db,
            warnings: self.warnings,
        })
    }
}
// sqlparser 0.53 no reconoce ROW_FORMAT en las opciones de almacenamiento.
fn take_row_format(tokens: &mut Vec<TokenWithSpan>) -> Option<String> {
    let mut depth = 0usize;
    let mut closed = false;
    let mut i = 0;
    while i < tokens.len() {
        match &tokens[i].token {
            Token::LParen => depth += 1,
            Token::RParen if depth > 0 => {
                depth -= 1;
                closed |= depth == 0;
            }
            Token::Word(w)
                if closed
                    && depth == 0
                    && w.quote_style.is_none()
                    && w.value.eq_ignore_ascii_case("ROW_FORMAT") =>
            {
                let mut value = i + 1;
                if tokens.get(value).is_some_and(|t| t.token == Token::Eq) {
                    value += 1;
                }
                if let Some(Token::Word(format)) = tokens.get(value).map(|t| &t.token) {
                    if matches!(
                        format.value.to_ascii_uppercase().as_str(),
                        "DEFAULT" | "DYNAMIC" | "FIXED" | "COMPRESSED" | "REDUNDANT" | "COMPACT"
                    ) {
                        let value_str = format.value.to_ascii_uppercase();
                        tokens.drain(i..=value);
                        return Some(value_str);
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

// phpMyAdmin puede añadir el contador al final del mismo ALTER que modifica la clave.
fn take_next_id(tokens: &mut Vec<TokenWithSpan>, alter: bool) -> Result<Option<u64>, String> {
    let mut depth = 0usize;
    let mut closed = false;
    for i in 0..tokens.len() {
        match &tokens[i].token {
            Token::LParen => depth += 1,
            Token::RParen if depth > 0 => {
                depth -= 1;
                closed |= depth == 0;
            }
            tok if depth == 0
                && word(tok, "AUTO_INCREMENT")
                && ((closed && !alter)
                    || (alter && i > 0 && tokens[i - 1].token == Token::Comma)) =>
            {
                let n =
                    i + 1 + usize::from(tokens.get(i + 1).is_some_and(|t| t.token == Token::Eq));
                if let Some(Token::Number(value, _)) = tokens.get(n).map(|t| &t.token) {
                    let next = value
                        .parse::<u64>()
                        .map_err(|_| "Contador AUTO_INCREMENT inválido.")?;
                    tokens.drain(i - usize::from(alter)..=n);
                    return Ok(Some(next));
                }
            }
            _ => {}
        }
    }
    Ok(None)
}
fn word(tok: &Token, value: &str) -> bool {
    matches!(tok, Token::Word(w) if w.quote_style.is_none() && w.value.eq_ignore_ascii_case(value))
}

// MySQL permite situar el método de índice después de las columnas.
fn normalize_index_method(tokens: &mut Vec<TokenWithSpan>) {
    let mut i = 0;
    let mut depth = 0usize;
    let mut index = false;
    let mut start = 0;
    while i < tokens.len() {
        match &tokens[i].token {
            Token::LParen => {
                if depth == 0 {
                    start = i;
                }
                depth += 1
            }
            Token::RParen => depth = depth.saturating_sub(1),
            Token::Comma if depth == 0 => index = false,
            tok if depth == 0 && word(tok, "ADD") => {
                index = tokens
                    .get(i + 1)
                    .is_some_and(|t| ["KEY", "INDEX"].iter().any(|s| word(&t.token, s)));
            }
            tok if depth == 0
                && index
                && word(tok, "USING")
                && tokens[i - 1].token == Token::RParen
                && tokens
                    .get(i + 1)
                    .is_some_and(|t| word(&t.token, "BTREE") || word(&t.token, "HASH")) =>
            {
                // Para índices ordinarios el analizador requiere USING antes de las columnas.
                tokens[start..i + 2].rotate_right(2);
                i += 2;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
}

// sqlparser 0.53 consume la comilla inicial del host de DEFINER=`usuario`@`host`
// si permite @ al inicio de un identificador. Solo se cambia el análisis léxico.
#[derive(Debug)]
struct MysqlTokens;
impl Dialect for MysqlTokens {
    fn dialect(&self) -> std::any::TypeId {
        MySqlDialect {}.dialect()
    }
    fn is_identifier_start(&self, ch: char) -> bool {
        ch != '@' && MySqlDialect {}.is_identifier_start(ch)
    }
    fn is_identifier_part(&self, ch: char) -> bool {
        MySqlDialect {}.is_identifier_part(ch)
    }
    fn is_delimited_identifier_start(&self, ch: char) -> bool {
        MySqlDialect {}.is_delimited_identifier_start(ch)
    }
    fn supports_string_literal_backslash_escape(&self) -> bool {
        true
    }
    fn supports_numeric_prefix(&self) -> bool {
        true
    }
}

fn type_name(ty: &sqlparser::ast::DataType) -> String {
    if let sqlparser::ast::DataType::Enum(values, None) = ty {
        let mut names = Vec::new();
        for value in values {
            let sqlparser::ast::EnumMember::Name(name) = value else {
                return ty.to_string();
            };
            names.push(format!(
                "'{}'",
                name.replace('\\', "\\\\").replace('\'', "''")
            ));
        }
        return format!("enum({})", names.join(","));
    }
    ty.to_string().to_ascii_lowercase().replace(", ", ",")
}
fn parse(sql: &str, name: &str, engine: &str) -> Result<Preview, String> {
    if sql.len() > LIMIT {
        return Err("El SQL supera los 2 MiB.".into());
    }
    let dialect: &dyn Dialect = match engine {
        "MySQL" | "MariaDB" => &MySqlDialect {},
        "SQLite" => &SQLiteDialect {},
        "SQL Server" => &MsSqlDialect {},
        _ => &PostgreSqlDialect {},
    };
    let mysql = matches!(engine, "MySQL" | "MariaDB");
    let lexer: &dyn Dialect = if mysql { &MysqlTokens } else { dialect };
    let tokens = Tokenizer::new(lexer, sql.trim_start_matches('\u{feff}'))
        .tokenize_with_location()
        .map_err(err)?;
    let mut schema = Schema::default();
    let mut constraints = Vec::new();
    let mut changes = Vec::new();
    let mut dropped = HashSet::new();
    let mut views = HashSet::new();

    let mut statement: Vec<TokenWithSpan> = Vec::new();
    // GO es un separador de lotes solo si ocupa su propia línea.
    let tokens: Vec<_> = tokens
        .into_iter()
        .filter(|t| !matches!(t.token, Token::Whitespace(_)))
        .collect();
    for (i, t) in tokens.iter().enumerate() {
        let go = engine == "SQL Server"
            && matches!(&t.token,Token::Word(w) if w.quote_style.is_none() && w.value.eq_ignore_ascii_case("go"))
            && (i == 0 || tokens[i - 1].span.end.line < t.span.start.line)
            && tokens
                .get(i + 1)
                .is_none_or(|next| next.span.start.line > t.span.end.line);
        if !go && t.token != Token::SemiColon {
            statement.push(t.clone())
        }
        if go || t.token == Token::SemiColon || i + 1 == tokens.len() {
            if statement.is_empty() {
                continue;
            }
            let mut chunk = std::mem::take(&mut statement);
            let mut words = chunk.iter().map(|t| &t.token);
            let [first, second, third] =
                std::array::from_fn(|_| words.next().unwrap_or(&Token::EOF));
            let create = word(first, "create")
                && (word(second, "table")
                    || (["temporary", "temp", "unlogged", "external"]
                        .iter()
                        .any(|s| word(second, s))
                        && word(third, "table")));
            let alter = word(first, "alter") && word(second, "table");
            if !create && !alter {
                // phpMyAdmin declara una tabla provisional y la sustituye por una vista.
                if mysql
                    && word(first, "DROP")
                    && word(second, "TABLE")
                    && word(third, "IF")
                    && chunk.len() == 5
                    && word(&chunk[3].token, "EXISTS")
                {
                    if let Token::Word(name) = &chunk[4].token {
                        dropped.insert(name.value.to_ascii_lowercase());
                    }
                }
                if mysql
                    && word(first, "CREATE")
                    && (word(second, "VIEW")
                        || word(second, "ALGORITHM")
                        || word(second, "DEFINER")
                        || word(second, "SQL"))
                {
                    if let Some(pair) = chunk.windows(2).find(|pair| word(&pair[0].token, "VIEW")) {
                        if let Token::Word(name) = &pair[1].token {
                            let name = name.value.to_ascii_lowercase();
                            if dropped.contains(&name) {
                                views.insert(name);
                            }
                        }
                    }
                }
                continue;
            }

            let next_id = if mysql {
                take_next_id(&mut chunk, alter)?
            } else {
                None
            };
            let row_format = if mysql && create {
                take_row_format(&mut chunk)
            } else {
                None
            };
            if mysql && alter {
                normalize_index_method(&mut chunk);
            }
            let mut statements = Parser::new(dialect)
                .with_recursion_limit(40)
                .with_tokens_with_locations(chunk)
                .parse_statements()
                .map_err(|e| format!("Revisa el SQL. {e}"))?;
            match statements.pop() {
                Some(Statement::CreateTable(t)) => {
                    let name = last(&t.name);
                    let idx = schema.tables.len();
                    if schema
                        .indexes
                        .insert(name.to_ascii_lowercase(), idx)
                        .is_some()
                    {
                        return Err(format!(
                            "Nombre de tabla repetido: {name}. Usa nombres distintos entre esquemas."
                        ));
                    }
                    if t.columns.is_empty() {
                        return Err(format!("Define las columnas de {name} de forma explícita."));
                    }
                    if t.name.0.len() > 1 {
                        schema
                            .warnings
                            .push(format!("{} se importará como {name}.", t.name));
                    }
                    schema.tables.push(Table {
                        id: uid(),
                        name,
                        color: COLORS[idx % COLORS.len()].into(),
                        storage: if mysql {
                            TableOptions {
                                engine: t.engine.map(|e| e.name),
                                charset: t.default_charset,
                                collation: t.collation,
                                row_format,
                                next_id: next_id.or(t.auto_increment_offset.map(u64::from)),
                                ..Default::default()
                            }
                        } else {
                            Default::default()
                        },
                        ..Default::default()
                    });
                    for col in t.columns {
                        schema.column(idx, col)
                    }
                    constraints.extend(t.constraints.into_iter().map(|c| (idx, c)));
                }
                Some(Statement::AlterTable {
                    name, operations, ..
                }) => changes.push((last(&name), operations, next_id)),
                _ => return Err("Definición de tabla no compatible.".into()),
            }
        }
    }

    for (table, ops, next_id) in changes {
        let idx = schema.index(&table)?;
        if next_id.is_some() {
            schema.tables[idx].storage.next_id = next_id;
        }
        for op in ops {
            match op {
                AlterTableOperation::AddConstraint(c) => constraints.push((idx, c)),
                AlterTableOperation::AddColumn { column_def, .. } => schema.column(idx, column_def),
                AlterTableOperation::ModifyColumn {
                    col_name,
                    data_type,
                    options,
                    ..
                } if matches!(engine, "MySQL" | "MariaDB") => {
                    let col = schema.tables[idx]
                        .cols
                        .iter_mut()
                        .find(|c| c.name.eq_ignore_ascii_case(&col_name.value))
                        .ok_or_else(|| format!("No existe la columna {table}.{col_name}."))?;
                    col.ty = type_name(&data_type);
                    col.auto_increment = options.iter().any(auto_increment);
                    col.required = options.iter().any(|o| matches!(o, ColumnOption::NotNull));
                    if options.iter().any(|o| {
                        !auto_increment(o)
                            && !matches!(o, ColumnOption::NotNull | ColumnOption::Null)
                    }) {
                        schema.warnings.push(format!(
                            "Revisa las opciones adicionales de MODIFY en {table}.{col_name}."
                        ));
                    }
                }
                _ => schema
                    .warnings
                    .push(format!("{table} · Operación ALTER TABLE no compatible.")),
            }
        }
    }
    for (i, c) in constraints {
        schema.constraint(i, c)?
    }
    if !views.is_empty() {
        schema
            .tables
            .retain(|t| !views.contains(&t.name.to_ascii_lowercase()));
        schema.indexes = schema
            .tables
            .iter()
            .enumerate()
            .map(|(i, t)| (t.name.to_ascii_lowercase(), i))
            .collect();
        schema
            .foreign
            .retain(|fk| !views.contains(&fk.table.to_ascii_lowercase()));
    }
    schema.finish(name, engine)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn phpmyadmin_dump() {
        let ddl = "CREATE TABLE `parent` (`id` bigint UNSIGNED NOT NULL, code char(36), `row_format` varchar(20) DEFAULT 'USING BTREE')
            ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci ROW_FORMAT=DYNAMIC;
            CREATE TABLE child (code char(36), parent_id bigint UNSIGNED);
            ALTER TABLE parent ADD PRIMARY KEY (id) USING BTREE, ADD UNIQUE KEY u (code) USING BTREE;
            ALTER TABLE child ADD KEY idx (code) USING BTREE;
            ALTER TABLE parent MODIFY id bigint UNSIGNED NOT NULL AUTO_INCREMENT;
            ALTER TABLE child ADD CONSTRAINT fk FOREIGN KEY (code) REFERENCES parent(code),
                ADD FOREIGN KEY (parent_id) REFERENCES parent(id);";
        for engine in ["MySQL", "MariaDB"] {
            let p = parse(ddl, "demo", engine).unwrap();
            assert!(p.warnings.is_empty(), "{:?}", p.warnings);
            let db = Project::parse(&serde_json::to_string(&p.project).unwrap()).unwrap();
            assert_eq!(db.refs.len(), 2);
            assert_eq!(db.tables[0].cols[0].ty, "bigint unsigned");
            assert!(db.tables[0].cols[1].unique);
            assert_eq!(db.tables[0].cols[2].name, "row_format");
            assert!(parse(&ddl.replace("DYNAMIC", "invalid_format"), "demo", engine).is_err());
        }
    }
    #[test]
    fn composite_unique_is_not_a_single_key() {
        let p=parse("CREATE TABLE a (code int, id int, UNIQUE(code,id)); CREATE TABLE b(code int REFERENCES a(code));","demo","MySQL").unwrap();
        assert!(p.project.refs.is_empty());
        assert!(!p.project.tables[0].cols[0].unique);
        assert_eq!(p.warnings.len(), 1);
    }

    #[test]
    fn enum_validation() {
        let mut db = parse(
            "CREATE TABLE t (state int); ALTER TABLE t MODIFY state ENUM('Ok','OK');",
            "demo",
            "MySQL",
        )
        .unwrap()
        .project;
        assert_eq!(db.tables[0].cols[0].ty, "enum('Ok','OK')");
        for invalid in [
            "enum()",
            "enum('a',)",
            "enum('a') DEFAULT 'b' -- )",
            "enum('a',func())",
            "enum('oops)",
        ] {
            db.tables[0].cols[0].ty = invalid.into();
            assert!(db.validate().is_err());
        }
        assert!(parse("CREATE TABLE t (`id int);", "demo", "MySQL").is_err());
    }
    #[test]
    fn six_dialects() {
        for engine in ENGINES {
            let p = parse(
                "CREATE TABLE orders (id INT PRIMARY KEY, price DECIMAL(10, 2) NOT NULL, client_id INT, FOREIGN KEY (client_id) REFERENCES clients(id));
            -- a ; in a comment
            CREATE TABLE clients (id INT NOT NULL, PRIMARY KEY (id));
            INSERT INTO clients VALUES(1);",
                "shop",
                engine,
            )
            .unwrap();
            assert!(p.warnings.is_empty(), "{engine} {:?}", p.warnings);
            let d = p.project;
            assert_eq!(d.refs[0].kind, "1:N");
            assert_eq!(d.tables.len(), 2);
            assert!(d.tables[0].cols[1].required);
            assert_eq!(d.tables[0].cols[1].ty, "decimal(10,2)");
            assert_ne!(d.tables[0].x, d.tables[1].x);
            assert_eq!(d.refs[0].to, d.tables[1].cols[0].id);
        }
    }

    #[test]
    fn inline_and_alter() {
        let p = parse(
            "CREATE TABLE public.users(id SERIAL PRIMARY KEY);
         CREATE TABLE profiles (user_id INTEGER UNIQUE REFERENCES public.users(id), note TEXT DEFAULT 'a;b');
         ALTER TABLE profiles ADD COLUMN manager_id INT;
         ALTER TABLE profiles ADD CONSTRAINT fk_mgr FOREIGN KEY(manager_id) REFERENCES public.users(id);",
            "demo",
            "PostgreSQL",
        )
        .unwrap();
        assert_eq!(p.project.refs.len(), 2);
        assert_eq!(p.project.refs[0].kind, "1:1");
        assert_eq!(p.project.refs[1].kind, "1:N");
    }
    #[test]
    fn quoted_and_batches() {
        let p = parse(
            "CREATE TABLE [dbo].[Users] ([id] INT PRIMARY KEY)\nGO\nCREATE TABLE [Posts] ([user_id] INT REFERENCES [dbo].[Users] ([id]))\nGO",
            "demo",
            "SQL Server",
        )
        .unwrap();
        assert_eq!(p.project.refs.len(), 1);
        let p = parse(
            "CREATE TABLE `people` (`id` INT AUTO_INCREMENT PRIMARY KEY, name VARCHAR(50)) ENGINE=InnoDB;",
            "demo",
            "MySQL",
        )
        .unwrap();
        assert_eq!(p.project.tables[0].name, "people");
    }
    #[test]
    fn warnings_and_errors() {
        let p = parse(
            "CREATE TABLE t (a INT REFERENCES missing(id), b INT, PRIMARY KEY(a,b), FOREIGN KEY(a,b) REFERENCES other(x,y));",
            "demo",
            "SQLite",
        )
        .unwrap();
        assert_eq!(p.warnings.len(), 2);
        assert!(p.project.refs.is_empty());
        for bad in [
            "DROP TABLE foo;",
            "CREATE TABLE bad (",
            "CREATE TABLE a(id int);CREATE TABLE A(id int);",
        ] {
            assert!(parse(bad, "demo", "PostgreSQL").is_err())
        }
    }
    #[test]
    fn file_is_read_only() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("01 demo.sql");
        let ddl = "\u{feff}CREATE TABLE users(id INTEGER PRIMARY KEY);";
        fs::write(&path, ddl).unwrap();
        let mut input = Import::new("SQLite");
        input.file(&path).unwrap();
        input.analyze();
        let p = input.finish().unwrap();
        assert_eq!(p.name, "_01_demo");
        assert_eq!(fs::read_to_string(path).unwrap(), ddl);
    }
}
