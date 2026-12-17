# Módulo 04 — Programación

## Descripción

Rutinas, triggers, firmas, Monaco y dependencias.

## Acceso

Programación, tecla 3 o doble clic en una tarjeta. SQLite ofrece únicamente triggers. Usuario local, sin middleware HTTP. Consulta el [mapa de acciones](../../04-rutas-api/rutas-web.md).

### 4.1 Catálogo y edición

- **Ruta** `programs / programPicker / newProgram / editProgram` → panel y diálogo
- **Handler** `programList, editProgram, validatePrograms`
- **Modelo** `Program`
- **Descripción** El nombre es único por clase sin distinguir mayúsculas. El menú permite centrar, duplicar o eliminar. Un objeto vacío o inactivo sigue disponible en el proyecto.

### 4.2 Parámetros

- **Ruta** `parameterMode / addParam` → propiedades
- **Handler** `parameterPanel, splitSignature, parseParameter`
- **Modelo** `parameters, returns`
- **Descripción** El texto de firma es la representación persistida. Las filas reconocen direcciones y tipos. Ante sintaxis no reconocida se mantiene el campo SQL. Las funciones requieren retorno.

| Motor | Direcciones en filas | Valor inicial |
|---|---|---|
| PostgreSQL y Supabase | IN, OUT, INOUT | DEFAULT |
| MySQL y MariaDB | IN para funciones. IN, OUT, INOUT para procedimientos | Sin control de valor |
| SQL Server | IN para funciones. IN y OUTPUT para procedimientos. Nombre con @ | Signo igual |
| SQLite | Solo triggers | No aplica |

### 4.3 Editor

- **Ruta** `templates / suggestCode / formatCode` → Monaco
- **Handler** `mountSQL, sqlSuggestions, templatesFor`
- **Modelo** `code, tablas, parámetros`
- **Descripción** La plantilla sustituye la selección o se inserta en el cursor. Las sugerencias incluyen columnas, alias simples, rutinas, parámetros y registros de trigger. Ctrl+Espacio sugiere, Alt+Mayús+F formatea y Ctrl+S guarda. El cierre libera editor, modelo y proveedor.

### 4.4 Dependencias

- **Ruta** `togglePrograms / focusProgram` → tarjetas y pie del panel
- **Handler** `dependencies, preparePrograms, programEdges, highlightProgram`
- **Modelo** `programNodes derivados`
- **Descripción** La tabla activa al trigger por ID. Las demás flechas provienen de nombres en SQL tras excluir comentarios y cadenas simples. El escáner reconoce FROM, JOIN, UPDATE, INSERT INTO, DELETE FROM, MERGE INTO y TRUNCATE. No resuelve completamente CTE, SQL dinámico ni alias complejos. Renombrar una tabla no reescribe el SQL.

## Flujo

```mermaid
sequenceDiagram
  actor U as Persona
  participant P as editProgram
  participant M as Monaco
  participant D as db
  U->>P: Crear o editar
  P->>M: mountSQL
  M-->>P: Código al enviar
  P->>D: commit del objeto validado
  D->>D: preparePrograms y cálculo de flechas
```

## Cómo extender

1. Para otro motor revisa `availableKinds`, `triggerTimes`, `multiEvent`, `parameterModes` y `sqlDialects`.
2. Modifica plantillas y sugerencias junto a `exportPrograms`. Conserva la edición manual de firmas.
3. Prueba borradores, cambio de tabla, duplicación y eliminación del objeto activador.

## Archivos clave

```text
src/programs.js
src/parameters.js
src/sql-editor.js
src/program-draw.js
src/program-export.js
tools/editor.mjs
```
