# Módulos funcionales

Consulta el [mapa de módulos en Rust](../01-arquitectura/nativa.md) para localizar las funciones equivalentes en el editor nativo.

El apartado de preferencias incluye el [actualizador nativo](07-preferencias-atajos/overview.md#75-actualizaciones-nativas).

```text
DBDrawer
├── Documento
│   ├── 01 Espacios y proyectos
│   └── 02 Tablas y relaciones
├── Edición
│   ├── 03 Lienzo y grupos
│   └── 04 Programación
├── Salida
│   ├── 05 Exportación SQL
│   └── 06 Exportación visual
└── Dispositivo
    └── 07 Preferencias y atajos
```

Los nombres de archivo sin carpeta pertenecen a `src/`, salvo `workspace.rs` en `src-tauri/src/`. `index.html` y `styles.css` son comunes. El acceso usa acciones y controles de una ventana local. No hay middleware HTTP.

| Código | Módulo | Control de entrada |
|---|---|---|
| `workspaces.js`, `main.js`, `workspace.rs` | [Espacios y proyectos](01-espacios-proyectos/overview.md) | Carpetas registradas y archivos abiertos |
| `main.js`, `types.js` | [Tablas y relaciones](02-tablas-relaciones/overview.md) | Validación de identificadores y claves |
| `main.js`, `groups.js`, `layout.js`, `program-draw.js` | [Lienzo y grupos](03-lienzo-grupos/overview.md) | Modo de interacción y selección |
| `programs.js`, `parameters.js`, `sql-editor.js`, `program-draw.js` | [Programación](04-programacion/overview.md) | Capacidades del motor |
| `export-dialog.js`, `program-export.js` | [Exportación SQL](05-exportacion-sql/overview.md) | Estado y cuerpo del programa |
| `export-dialog.js`, `image-export.js`, `pdf-layout.js`, `tools/pdf.mjs` | [Exportación visual](06-exportacion-visual/overview.md) | Selección y límites de tamaño |
| `main.js`, `shortcuts.js`, `updates.js` | [Preferencias y atajos](07-preferencias-atajos/overview.md) | Conflictos, contexto del teclado y actualizaciones de escritorio |

[Índice general](../README.md) · [Acciones de interfaz](../04-rutas-api/rutas-web.md) · [Comandos nativos](../04-rutas-api/rutas-api.md)
