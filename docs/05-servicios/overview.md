# Servicios, helpers e integraciones

La variante nativa implementa en Rust la [vista previa y la exportación](../01-arquitectura/nativa.md#diálogos-configuración-y-exportación) y el [actualizador de GitHub Releases](../01-arquitectura/nativa.md#actualizaciones-nativas). La sección siguiente corresponde a la edición anterior con Tauri.

## Servicios de Tauri

```text
src/
  main.js, workspaces.js                coordinación y estado
  updates.js                            avisos, notas e instalación
  layout.js, groups.js, types.js        reglas y geometría
  programs.js, parameters.js            objetos y firmas
  sql-editor.js, program-draw.js        edición y dependencias
  program-export.js, export-dialog.js   selección y DDL
  image-export.js, pdf-layout.js        escena y paginación
src-tauri/src/
  lib.rs, workspace.rs                  IPC y sistema operativo
  updates.rs                            consulta e instalación firmada
tools/
  editor.mjs, pdf.mjs, build-*.mjs      adaptadores y empaquetado
  update-manifest.mjs                   versión, notas y paquetes firmados
```

El proyecto usa funciones, cierres y estado de Tauri. Un helper de cálculo recibe entradas y devuelve datos. Una función coordinadora decide cuándo modificar estado, abrir UI o hacer E/S. No hay contenedor de servicios JavaScript.

`releaseNotes` escapa el texto del manifiesto antes de dar formato a encabezados, viñetas y negritas. Los enlaces se muestran como texto. Leer las notas no requiere otra petición ni inicia la instalación.

| Clase o unidad | Función concreta | Dependencia o efecto |
|---|---|---|
| `$, esc, btn, icon` | Resolver DOM y construir marcado | `paths` y delegación por data-action |
| `modal, popup, notify, notifyExport` | Formulario compartido, menús y avisos | DOM, temporizadores, promesas |
| `commit, restore, replaceProject` | Transiciones de documento | Historial, render, persistencia |
| `saveToDisk, readyToSwitch` | Serializar escrituras y retener conflictos | `pending` e IPC |
| `columnTypes` | Catálogos y controles numéricos | Motor del proyecto |
| `diagramLinks, routes, edgeGeometry` | Puertos, carriles y esquinas | Tabla y programa comparten tramos |
| `layoutTables, groupedLayout` | Evaluar posiciones y empaquetar bloques | Aspecto del lienzo, conexiones |
| `dependencies, programEdges` | Clasificar usos y dibujar flechas | SQL textual y relación de activación |
| `mountSQL, sqlSuggestions` | Ciclo del editor y sugerencias | Monaco, proveedor por lenguaje, worker Blob |
| `splitSignature, parameterPanel` | Firma textual y editor por filas | Direcciones, tipos y valores iniciales |
| `selectedSQL, exportPrograms` | Estructura, declaraciones y avisos | `sqlMask` y `orderedPrograms` |
| `diagramScene, rasterizeDiagram` | Contenido SVG y PNG | SVG DOM, Canvas, Blob |
| `pdfLayout, pdfPreview, DiagramPDF.create` | Misma geometría para vista y documento | PDFKit cargado bajo demanda |
| `Files, LastExport` | Estado en memoria protegido por Mutex | Tauri State |
| `recent, remember, projects` | Registro y enumeración | Sistema de archivos local |
| `write_file, write_export` | Escritura temporal y política de sustitución | tempfile |
| `rfd::AsyncFileDialog, OpenerExt` | Seleccionar destinos y abrir resultados | Aplicación asociada del sistema |

## Variaciones por motor

| Motor | Editor y eventos de trigger | Exportación |
|---|---|---|
| PostgreSQL, Supabase | pgsql, BEFORE o AFTER, múltiples eventos, NEW y OLD | PL/pgSQL, función auxiliar por trigger y retorno por operación si falta retorno final. OUT o INOUT pueden determinar el retorno. |
| MySQL, MariaDB | mysql, BEFORE o AFTER, un evento, NEW y OLD | Identificadores entre acentos graves, DELIMITER elegido según contenido, FOR EACH ROW |
| SQLite | sql, BEFORE o AFTER, un evento | Solo triggers, claves foráneas en CREATE TABLE |
| SQL Server | sql, AFTER o INSTEAD OF, múltiples eventos, inserted y deleted | Corchetes, lotes GO, dbo en rutinas, parámetros con @ y OUTPUT cuando corresponda |

`sqlDialects` separa el lenguaje de resaltado del dialecto del formateador. Supabase comparte catálogo y sintaxis PostgreSQL e incorpora sugerencias de auth. Estos motores no son servicios remotos consumidos por DBDrawer.

El actualizador de escritorio consulta `https://github.com/mcortesdev/DBDrawer/releases/latest/download/latest.json` sin credenciales. La consulta no envía el proyecto. El plugin compara la versión local, elige el paquete y verifica la firma con la clave pública de `tauri.conf.json` y la versión firmada. Consulta los [comandos IPC](../04-rutas-api/rutas-api.md#actualizaciones) y la [configuración de distribución](../06-desarrollo/comandos.md#firma-de-actualizaciones).
