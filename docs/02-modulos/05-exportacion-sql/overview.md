# Módulo 05 — Exportación SQL

## Descripción

Selección, DDL y diferencias por motor.

## Acceso

Exportar → SQL o Ctrl + Shift + E. La selección SQL pertenece al diálogo y es independiente del diagrama. Usuario local, sin middleware HTTP. Consulta el [mapa de acciones](../../04-rutas-api/rutas-web.md).

### 5.1 Filtrar objetos

- **Ruta** `sql / data-format=sql` → selector de objetos
- **Handler** `openExport, exportSections, exclusionReason`
- **Modelo** `Set de IDs`
- **Descripción** Los controles permiten selección total, por grupo, categoría o elemento. Inactivos, cuerpos vacíos o solo con comentarios y triggers sin tabla se excluyen. Sin sentencias se desactiva guardar.

### 5.2 Generar estructura

- **Ruta** `refresh` → vista previa SQL
- **Handler** `selectedSQL`
- **Modelo** `Table, Column, Ref`
- **Descripción** Emite tablas y PK. Solo incluye FK si ambos extremos se eligieron. SQLite las integra en CREATE TABLE y los demás motores usan ALTER TABLE. Las advertencias identifican claves omitidas y dependencias externas detectadas.

### 5.3 Generar programas

- **Ruta** `submit` → archivo .sql
- **Handler** `orderedPrograms, exportPrograms, programBlock`
- **Modelo** `Program`
- **Descripción** Ordena las funciones llamadas directamente antes de sus consumidoras y después añade procedimientos y triggers. Una tabla de trigger puede existir en destino sin exportarse. El generador envuelve cuerpos y conserva bloques completos. No valida el dialecto ni ejecuta el resultado.

## Flujo

```mermaid
sequenceDiagram
  actor U as Persona
  participant S as Selector
  participant G as selectedSQL
  U->>S: Cambiar selección
  S->>G: Proyecto e IDs
  G->>G: DDL y exportPrograms
  G-->>S: content y warnings
  U->>S: Confirmar
  S->>S: download del mismo content
```

## Cómo extender

1. Ajusta tanto el DDL como las rutinas y sus delimitadores en `program-export.js`.
2. Mantén `exclusionReason` compartida con el selector. Prueba dependencias omitidas, cuerpos con comentarios y delimitadores dentro del código.
3. Ejecuta `node tools/program-export.test.mjs`. La suite comprueba cadenas y ejecuta triggers SQLite.

## Archivos clave

```text
src/export-dialog.js
src/program-export.js
src/parameters.js
src/program-draw.js
src/main.js
tools/program-export.test.mjs
```
