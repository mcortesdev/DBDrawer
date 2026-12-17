use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
pub type Extra = BTreeMap<String, serde_json::Value>;
pub const ENGINES: [&str; 6] = [
    "PostgreSQL",
    "MySQL",
    "MariaDB",
    "SQLite",
    "SQL Server",
    "Supabase",
];
pub const COLORS: [&str; 6] = [
    "#5ddbbb", "#639eff", "#bb8aff", "#f6b460", "#f27d9b", "#57d2f3",
];
pub fn uid() -> String {
    uuid::Uuid::new_v4().to_string()
}
pub fn types(engine: &str) -> &'static str {
    match engine {
        "SQLite" => "integer real text blob numeric",
        "MySQL" | "MariaDB" => {
            "tinyint smallint mediumint int integer bigint decimal numeric float double char varchar tinytext text mediumtext longtext date time datetime timestamp year binary varbinary tinyblob blob mediumblob longblob boolean bit json geometry point"
        }
        "SQL Server" => {
            "tinyint smallint int bigint decimal numeric float real smallmoney money char varchar nchar nvarchar date time datetime datetime2 datetimeoffset smalldatetime binary varbinary rowversion bit uniqueidentifier xml geography geometry hierarchyid"
        }
        _ => {
            "smallint int integer bigint smallserial serial bigserial decimal numeric real float8 money char varchar text date time timetz timestamp timestamptz interval boolean uuid json jsonb bytea xml inet cidr macaddr"
        }
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub engine: String,
    pub tables: Vec<Table>,
    pub refs: Vec<Link>,
    #[serde(default)]
    pub groups: Vec<Group>,
    #[serde(default)]
    pub programs: Vec<Program>,
    #[serde(flatten)]
    pub extra: Extra,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct SqlIndex {
    pub name: Option<String>,
    pub columns: Vec<String>,
    pub unique: bool,
    pub method: Option<String>,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct TableOptions {
    pub engine: Option<String>,
    pub charset: Option<String>,
    pub collation: Option<String>,
    pub row_format: Option<String>,
    pub next_id: Option<u64>,
    pub primary_method: Option<String>,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Table {
    pub id: String,
    pub name: String,
    pub color: String,
    pub x: f32,
    pub y: f32,
    pub cols: Vec<Column>,
    #[serde(default)]
    pub junction: bool,
    #[serde(default)]
    pub indexes: Vec<SqlIndex>,
    #[serde(default)]
    pub storage: TableOptions,
    #[serde(flatten)]
    pub extra: Extra,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Column {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub ty: String,
    pub pk: bool,
    #[serde(default)]
    pub auto_increment: bool,
    #[serde(default)]
    pub unique: bool,
    pub required: bool,
    #[serde(flatten)]
    pub extra: Extra,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Link {
    pub id: String,
    pub from: String,
    pub to: String,
    #[serde(default = "kind")]
    pub kind: String,
    #[serde(default)]
    pub offset: BTreeMap<String, f32>,
    #[serde(flatten)]
    pub extra: Extra,
}
fn kind() -> String {
    "1:N".into()
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Group {
    pub id: String,
    pub name: String,
    pub color: String,
    pub members: Vec<String>,
    #[serde(flatten)]
    pub extra: Extra,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Program {
    pub id: String,
    pub name: String,
    pub description: String,
    pub enabled: bool,
    pub kind: String,
    pub code: String,
    pub x: f32,
    pub y: f32,
    pub table_id: String,
    pub events: Vec<String>,
    pub timing: String,
    pub parameters: String,
    pub returns: String,
    #[serde(flatten)]
    pub extra: Extra,
}
impl Column {
    pub fn compatible_key(&self, other: &Column) -> bool {
        let a = self.key_type();
        let b = other.key_type();
        let integer = |s: &str| s.eq_ignore_ascii_case("int") || s.eq_ignore_ascii_case("integer");
        a.eq_ignore_ascii_case(b) || (integer(a) && integer(b))
    }
    pub fn new(name: &str, ty: &str, pk: bool) -> Self {
        Self {
            id: uid(),
            name: name.into(),
            ty: ty.into(),
            pk,
            required: pk,
            ..Default::default()
        }
    }
    pub fn key_type(&self) -> &str {
        match self.ty.to_ascii_lowercase().as_str() {
            "serial" => "integer",
            "bigserial" => "bigint",
            "smallserial" => "smallint",
            _ => &self.ty,
        }
    }
}
impl Table {
    pub fn height(&self) -> f32 {
        48. + 33. * self.cols.len() as f32
    }
    pub fn simple(&self, c: &Column) -> bool {
        c.pk && self.cols.iter().filter(|c| c.pk).count() == 1
    }
    pub fn candidate(&self, c: &Column) -> bool {
        c.unique || self.simple(c)
    }
}
fn valid(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .enumerate()
            .all(|(i, b)| b == b'_' || b.is_ascii_alphabetic() || i > 0 && b.is_ascii_digit())
}
// Solo se admiten literales entre comillas simples, sin expresiones ni comentarios.
fn valid_enum(mut args: &str) -> bool {
    loop {
        let Some(mut text) = args.trim_start().strip_prefix('\'') else {
            return false;
        };
        loop {
            let Some(i) = text.find(['\'', '\\', '\0']) else {
                return false;
            };
            text = &text[i..];
            if text.starts_with("''") || text.starts_with("\\\\") {
                text = &text[2..];
                continue;
            }
            let Some(rest) = text.strip_prefix('\'') else {
                return false;
            };
            let rest = rest.trim_start();
            if rest.is_empty() {
                return true;
            }
            let Some(next) = rest.strip_prefix(',') else {
                return false;
            };
            args = next;
            break;
        }
    }
}
fn valid_type(s: &str, engine: &str) -> bool {
    if matches!(engine, "MySQL" | "MariaDB")
        && s.get(..5).is_some_and(|v| v.eq_ignore_ascii_case("enum("))
    {
        return s[5..].strip_suffix(')').is_some_and(valid_enum);
    }
    let lower = s.to_ascii_lowercase();
    let s = if let Some(base) = lower.strip_suffix(" unsigned") {
        if !matches!(engine, "MySQL" | "MariaDB")
            || !matches!(
                base.split('(').next().unwrap_or(""),
                "tinyint"
                    | "smallint"
                    | "mediumint"
                    | "int"
                    | "integer"
                    | "bigint"
                    | "decimal"
                    | "numeric"
                    | "float"
                    | "double"
                    | "real"
            )
        {
            return false;
        }
        base
    } else {
        s
    };
    let Some((name, rest)) = s.split_once('(') else {
        return valid(s) && !s.starts_with('_');
    };
    let Some(args) = rest.strip_suffix(')') else {
        return false;
    };
    let digits = |n: &str| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    valid(name)
        && !name.starts_with('_')
        && args.split_once(',').map_or_else(
            || digits(args),
            |(a, b)| digits(a) && digits(b.trim_start()),
        )
}
fn color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
}
impl Project {
    pub fn new(name: &str, engine: &str) -> Self {
        Self {
            name: name.into(),
            engine: engine.into(),
            ..Default::default()
        }
    }
    pub fn column(&self, id: &str) -> Option<(&Table, &Column)> {
        self.tables
            .iter()
            .find_map(|t| t.cols.iter().find(|c| c.id == id).map(|c| (t, c)))
    }
    pub fn validate(&self) -> Result<(), String> {
        if !valid(&self.name) || !ENGINES.contains(&self.engine.as_str()) {
            return Err(
                "Revisa el motor y el nombre del proyecto. Usa letras, números y guion bajo."
                    .into(),
            );
        }
        let mut ids = HashSet::new();
        let mut register = |id: &String| -> Result<(), String> {
            if id.len() != 36
                || !id
                    .bytes()
                    .all(|b| b == b'-' || b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                || !ids.insert(id.clone())
            {
                return Err("Identificador inválido o repetido".into());
            }
            Ok(())
        };
        let mut names = HashSet::new();
        for t in &self.tables {
            register(&t.id)?;
            if !valid(&t.name)
                || !names.insert(t.name.to_lowercase())
                || t.cols.is_empty()
                || !color(&t.color)
            {
                return Err("Revisa el nombre, el color y las columnas de la tabla.".into());
            }
            let mysql = matches!(self.engine.as_str(), "MySQL" | "MariaDB");
            let opts = &t.storage;
            let method_ok =
                |m: &Option<String>| matches!(m.as_deref(), None | Some("BTREE" | "HASH"));
            if [&opts.engine, &opts.charset, &opts.collation]
                .into_iter()
                .flatten()
                .any(|s| !valid(s))
                || !matches!(
                    opts.row_format.as_deref(),
                    None | Some(
                        "DEFAULT" | "DYNAMIC" | "FIXED" | "COMPRESSED" | "REDUNDANT" | "COMPACT"
                    )
                )
                || !method_ok(&opts.primary_method)
            {
                return Err(format!(
                    "Opciones de almacenamiento inválidas en {}.",
                    t.name
                ));
            }
            for idx in &t.indexes {
                let mut seen = HashSet::new();
                if idx.columns.is_empty()
                    || !method_ok(&idx.method)
                    || idx
                        .name
                        .as_ref()
                        .is_some_and(|n| n.is_empty() || n.contains('\0'))
                    || idx
                        .columns
                        .iter()
                        .any(|id| !seen.insert(id) || !t.cols.iter().any(|c| &c.id == id))
                {
                    return Err(format!("Revisa las columnas del índice de {}.", t.name));
                }
            }
            let mut auto = false;
            let mut fields = HashSet::new();
            for c in &t.cols {
                register(&c.id)?;
                if c.auto_increment {
                    if auto
                        || !mysql
                        || !matches!(
                            c.ty.to_ascii_lowercase().split([' ', '(']).next(),
                            Some(
                                "tinyint"
                                    | "smallint"
                                    | "mediumint"
                                    | "int"
                                    | "integer"
                                    | "bigint"
                                    | "float"
                                    | "double"
                            )
                        )
                        || !(c.pk
                            || c.unique
                            || t.indexes.iter().any(|i| i.columns.first() == Some(&c.id)))
                    {
                        return Err(format!(
                            "{} requiere un solo AUTO_INCREMENT numérico e indexado en MySQL o MariaDB.",
                            t.name
                        ));
                    }
                    auto = true;
                }
                if !valid(&c.name)
                    || !fields.insert(c.name.to_lowercase())
                    || !valid_type(&c.ty, &self.engine)
                {
                    return Err(format!(
                        "Revisa el nombre y tipo de la columna {}.{}",
                        t.name, c.name
                    ));
                }
            }
        }
        let mut linked = HashSet::new();
        for r in &self.refs {
            register(&r.id)?;
            if r.offset
                .keys()
                .any(|k| !matches!(k.as_str(), "center" | "first" | "last" | "left" | "right"))
            {
                return Err("Desplazamiento de relación desconocido".into());
            }
            let (a, c) = self.column(&r.from).ok_or("Falta la columna de origen")?;
            let (b, d) = self.column(&r.to).ok_or("Falta la columna de destino")?;
            if r.from == r.to || !b.candidate(d) {
                return Err(
                    "El destino debe ser otra columna con clave primaria simple o UNIQUE.".into(),
                );
            }
            if r.kind == "N:M" {
                if !a.simple(c) || !b.simple(d) {
                    return Err("N:M requiere dos claves primarias simples.".into());
                }
                continue;
            }
            if !matches!(r.kind.as_str(), "1:1" | "1:N")
                || !linked.insert(&r.from)
                || !c.compatible_key(d)
            {
                return Err(
                    "Comprueba los tipos y que cada columna tenga una sola relación de salida."
                        .into(),
                );
            }
        }
        let mut members = HashSet::new();
        for g in &self.groups {
            register(&g.id)?;
            if !color(&g.color)
                || g.name.trim().is_empty()
                || g.name.chars().count() > 64
                || g.members.is_empty()
                || g.members
                    .iter()
                    .any(|m| !members.insert(m) || !self.tables.iter().any(|t| t.id == *m))
            {
                return Err("Cada tabla puede pertenecer a un único grupo con nombre.".into());
            }
        }
        let mut routines = HashSet::new();
        for p in &self.programs {
            register(&p.id)?;
            if !valid(&p.name)
                || p.name.len() > 64
                || !routines.insert((&p.kind, p.name.to_lowercase()))
            {
                return Err("Nombre de rutina no válido o duplicado.".into());
            }
            if p.kind == "trigger" {
                if !self.tables.iter().any(|t| t.id == p.table_id)
                    || p.events.is_empty()
                    || (p.timing != "AFTER"
                        && p.timing
                            != if self.engine == "SQL Server" {
                                "INSTEAD OF"
                            } else {
                                "BEFORE"
                            })
                    || (matches!(self.engine.as_str(), "SQLite" | "MariaDB" | "MySQL")
                        && p.events.len() != 1)
                    || p.events
                        .iter()
                        .any(|e| !matches!(e.as_str(), "INSERT" | "DELETE" | "UPDATE"))
                {
                    return Err("Selecciona la tabla y el evento del trigger.".into());
                }
            } else if self.engine == "SQLite"
                || !matches!(p.kind.as_str(), "function" | "procedure")
            {
                return Err("Rutina no compatible con el motor".into());
            }
        }
        Ok(())
    }
    pub fn parse(raw: &str) -> Result<Self, String> {
        let mut p: Self = serde_json::from_str(raw).map_err(|e| e.to_string())?;
        p.validate()?;
        let legacy: Vec<_> = p.refs.iter().filter(|r| r.kind == "N:M").cloned().collect();
        p.refs.retain(|r| r.kind != "N:M");
        for r in legacy {
            p.connect(r)?
        }
        Ok(p)
    }
    pub fn connect(&mut self, r: Link) -> Result<(), String> {
        if r.kind != "N:M" {
            self.refs.push(r);
            return Ok(());
        }
        let (a, c) = self.column(&r.from).ok_or("Selecciona el origen")?;
        let (b, d) = self.column(&r.to).ok_or("Selecciona el destino")?;
        if !a.simple(c) || !b.simple(d) || c.id == d.id {
            return Err("Selecciona dos claves primarias simples diferentes.".into());
        }
        if self.tables.iter().any(|t| {
            t.junction
                && [&c.id, &d.id].iter().all(|k| {
                    self.refs
                        .iter()
                        .any(|e| &e.to == *k && t.cols.iter().any(|col| col.id == e.from))
                })
        }) {
            return Err("Ya existe una tabla intermedia.".into());
        }
        let base = format!("{}_{}", a.name, b.name);
        let mut name = base.clone();
        let mut i = 2;
        while self
            .tables
            .iter()
            .any(|t| t.name.eq_ignore_ascii_case(&name))
        {
            name = format!("{base}_{i}");
            i += 1;
        }
        let cols = vec![
            Column::new(&format!("{}_1_id", a.name), c.key_type(), true),
            Column::new(&format!("{}_2_id", b.name), d.key_type(), true),
        ];
        let x = (a.x + b.x) / 2.;
        let mut y = (a.y + b.y) / 2.;
        while let Some(t) = self
            .tables
            .iter()
            .find(|t| (t.x - x).abs() < 300. && t.y < y + 170. && t.y + t.height() + 60. > y)
        {
            let next = t.y + t.height() + 80.;
            if next <= y || !next.is_finite() {
                return Err("Coordenadas fuera de rango".into());
            }
            y = next;
        }
        for (col, to) in cols.iter().zip([r.from, r.to]) {
            self.refs.push(Link {
                id: uid(),
                from: col.id.clone(),
                to,
                kind: kind(),
                ..Default::default()
            })
        }
        self.tables.push(Table {
            id: uid(),
            name,
            cols,
            x,
            y,
            color: COLORS[self.tables.len() % 6].into(),
            junction: true,
            ..Default::default()
        });
        Ok(())
    }
    pub fn prune(&mut self) {
        for t in &mut self.tables {
            t.indexes.retain(|i| {
                i.columns.iter().all(|id| {
                    t.cols
                        .iter()
                        .any(|c| &c.id == id && (!i.unique || i.columns.len() > 1 || c.unique))
                })
            });
        }
        let cols: HashSet<_> = self
            .tables
            .iter()
            .flat_map(|t| t.cols.iter().map(|c| &c.id))
            .collect();
        self.refs
            .retain(|r| cols.contains(&r.from) && cols.contains(&r.to));
        for g in &mut self.groups {
            g.members
                .retain(|id| self.tables.iter().any(|t| &t.id == id))
        }
        self.groups.retain(|g| !g.members.is_empty());
    }
    pub fn arrange(&mut self) {
        let mut order: Vec<_> = (0..self.tables.len()).collect();
        let mut neighbors = vec![vec![]; order.len()];
        let map: std::collections::HashMap<_, _> = self
            .tables
            .iter()
            .enumerate()
            .flat_map(|(i, t)| t.cols.iter().map(move |c| (&c.id, i)))
            .collect();
        for r in &self.refs {
            if let (Some(&a), Some(&b)) = (map.get(&r.from), map.get(&r.to)) {
                neighbors[a].push(b);
                neighbors[b].push(a)
            }
        }
        order.sort_by_key(|&i| std::cmp::Reverse(neighbors[i].len()));
        let mut seen = HashSet::new();
        let mut sorted = vec![];
        for i in order {
            if !seen.insert(i) {
                continue;
            }
            sorted.push(i);
            let mut k = sorted.len() - 1;
            while k < sorted.len() {
                for &j in &neighbors[sorted[k]] {
                    if seen.insert(j) {
                        sorted.push(j)
                    }
                }
                k += 1
            }
        }
        let n = (sorted.len() as f32).sqrt().ceil().max(1.) as usize;
        let mut y = 0.;
        for (row, chunk) in sorted.chunks(n).enumerate() {
            let mut h = 0f32;
            for (i, &idx) in chunk.iter().enumerate() {
                let t = &mut self.tables[idx];
                t.x = (if row % 2 == 0 { i } else { n - i - 1 }) as f32 * 360.;
                t.y = y;
                h = h.max(t.height())
            }
            y += h + 106.;
        }
        for (i, p) in self.programs.iter_mut().enumerate() {
            p.x = (i % n) as f32 * 360.;
            p.y = y + (i / n) as f32 * 180.;
        }
        for r in &mut self.refs {
            r.offset.clear()
        }
    }
}
