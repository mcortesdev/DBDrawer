# Documento de proyecto

Las relaciones requieren tipos compatibles. `Column::compatible_key` considera equivalentes INT e INTEGER tras normalizar los tipos seriales. Esta regla se aplica tanto al editor como a la [importación SQL](../02-modulos/08-importacion-sql/overview.md).

[model.rs](../../native/src/model.rs) define la representación JSON mediante Serde. Los identificadores enlazan entidades independientemente del orden visual.

| Tipo | Campos principales | Reglas |
|---|---|---|
| Project | name, engine, tables, refs, groups, programs | Motor de ENGINES. Grupos y rutinas ausentes se inicializan vacíos. |
| Table | id, name, color, x, y, cols, junction, indexes, storage | Nombre y color válidos, con columnas. junction identifica una tabla intermedia. |
| SqlIndex | name, columns, unique, method | columns referencia identificadores locales en orden. Se admiten BTREE y HASH. |
| TableOptions | engine, charset, collation, row_format, next_id, primary_method | Opciones de almacenamiento de MySQL y MariaDB. Los proyectos anteriores se leen sin índices ni opciones adicionales. |
| Column | id, name, type, pk, unique, required, auto_increment | El autoincremento está desactivado si se omite.  El campo Rust ty se serializa como type. unique indica una restricción individual y se considera falso en proyectos que omiten el campo. MySQL y MariaDB admiten el sufijo unsigned en tipos numéricos compatibles y ENUM con una lista de literales entre comillas simples. La clave primaria implica NOT NULL al exportar. |
| Link | id, from, to, kind, offset | Los extremos son identificadores de columnas. El tipo predeterminado es 1:N. |
| Group | id, name, color, members | Una tabla pertenece como máximo a un grupo. |
| Program | id, name, kind, enabled, code, description, parameters, returns, tableId, events, timing, x, y | Los triggers requieren tabla y evento compatibles. SQLite solo acepta triggers. |

Cada entidad reúne los campos adicionales en `extra` con `serde(flatten)`. Al ampliar el modelo, comprueba [compatibilidad](migraciones-seeders.md), validación, [ejemplo](../../native/tienda_online.dbdrawer), edición y exportación.
