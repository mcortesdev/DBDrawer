# Documento de proyecto

[model.rs](../../native/src/model.rs) define la representación JSON mediante Serde. Los identificadores enlazan entidades independientemente del orden visual.

| Tipo | Campos principales | Reglas |
|---|---|---|
| Project | name, engine, tables, refs, groups, programs | Motor de ENGINES. Grupos y rutinas ausentes se inicializan vacíos. |
| Table | id, name, color, x, y, cols, junction | Nombre y color válidos, con columnas. junction identifica una tabla intermedia. |
| Column | id, name, type, pk, required | El campo Rust ty se serializa como type. La clave primaria implica NOT NULL al exportar. |
| Link | id, from, to, kind, offset | Los extremos son identificadores de columnas. El tipo predeterminado es 1:N. |
| Group | id, name, color, members | Una tabla pertenece como máximo a un grupo. |
| Program | id, name, kind, enabled, code, description, parameters, returns, tableId, events, timing, x, y | Los triggers requieren tabla y evento compatibles. SQLite solo acepta triggers. |

Cada entidad reúne los campos adicionales en `extra` con `serde(flatten)`. Al ampliar el modelo, comprueba [compatibilidad](migraciones-seeders.md), validación, [ejemplo](../../native/tienda_online.dbdrawer), edición y exportación.
