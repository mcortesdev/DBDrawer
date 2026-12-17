# Módulo 02 — Tablas y relaciones

## Descripción

Columnas, tipos, claves y tablas intermedias.

## Acceso

Panel Tablas, panel Relaciones, barra inferior y puertos de columna. La edición se valida al guardar. Usuario local, sin middleware HTTP. Consulta el [mapa de acciones](../../04-rutas-api/rutas-web.md).

### 2.1 Tablas y columnas

- **Ruta** `add / edit / delete` → formulario de tabla
- **Handler** `editTable, removeTable, prune`
- **Modelo** `Table, Column`
- **Descripción** El catálogo depende del motor. Los tipos antiguos fuera de catálogo conservan su valor. Al eliminar una tabla se avisa de sus triggers, se depuran enlaces y se reducen o eliminan grupos vacíos.

Los límites siguientes pertenecen al control de edición de `src/types.js`. El motor de destino puede imponer restricciones adicionales.

| Catálogo | Ejemplos distintivos | Precisión y escala máximas del control |
|---|---|---|
| PostgreSQL y Supabase | serial, uuid, jsonb, timestamptz | 1000 y 1000 |
| MySQL | mediumint, longtext, point | 65 y 30 |
| MariaDB | Catálogo MySQL más uuid | 65 y 38 |
| SQL Server | nvarchar, rowversion, uniqueidentifier | 38 y 38 |
| SQLite | integer, real, text, blob, numeric | Sin argumentos de tipo |

El control propone decimal o numeric con precisión 10 y escala 2 cuando se parametrizan. Los campos de longitud dependen del prefijo y motor. Las sugerencias de rutinas omiten tipos que terminan en serial.

### 2.2 Claves y cardinalidad

- **Ruta** `link / editRef / deleteRef` → línea o formulario
- **Handler** `relation, relationError, simpleKey, sameType`
- **Modelo** `Ref`
- **Descripción** La FK sale de from y apunta a una PK simple en to. Una columna de origen no se reutiliza. En 1:N el origen no puede ser PK simple. En 1:1 el DDL añade UNIQUE cuando corresponde.

### 2.3 Muchos a muchos

- **Ruta** `link → N:M` → dos claves simples
- **Handler** `addJunction, keyType`
- **Modelo** `Table con junction, dos Ref`
- **Descripción** Crea una tabla editable con PK compuesta y dos referencias 1:N. Si se convierte una relación existente se quita esa relación en el mismo cambio.

### 2.4 Conexión directa

- **Ruta** `pointerdown / pointerup` → .port
- **Handler** `beginLink, previewLink, finishLink`
- **Modelo** `IDs de columnas`
- **Descripción** El arrastre propone extremos compatibles y abre el formulario para confirmar. Escape cancela el gesto.

## Flujo

```mermaid
sequenceDiagram
  actor U as Persona
  participant R as relation
  participant D as db
  U->>R: Elegir cardinalidad y extremos
  R->>R: relationError
  alt Error
    R-->>U: Conservar formulario
  else Muchos a muchos
    R->>D: commit con addJunction
  else Relación directa
    R->>D: commit de Ref
  end
```

## Cómo extender

1. Actualiza `types.js` y las restricciones de `editTable` y `validate` al modificar un tipo.
2. Coordina `relationError`, `keyType` y `selectedSQL` si cambia la compatibilidad de claves.
3. Prueba importación, edición de PK, eliminación y deshacer una N:M.

## Archivos clave

```text
src/main.js
src/types.js
src/programs.js
src/program-export.js
```
