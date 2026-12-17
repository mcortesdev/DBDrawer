# Arquitectura de DBDrawer

La [arquitectura nativa](nativa.md) tiene su propio punto de entrada y ciclo de eventos. Aquí se describe la aplicación Tauri.

- Elegir un espacio local o abrir un proyecto suelto.
- Modelar tablas, claves y agrupaciones en un lienzo.
- Escribir cuerpos SQL y ver sus dependencias estimadas.
- Guardar el proyecto editable y exportar una selección para otros usos.

El inicio, la barra lateral y el favicon usan [la D modular de DBDrawer](../../src/assets/dbdrawer.svg) directamente desde `src/index.html`. El símbolo combina dos bloques turquesa (`#5FDAD3`) y un arco morado (`#A285FF`). El README comparte el mismo SVG.

Tauri incorpora los iconos nativos de `src-tauri/icons/` mediante `bundle.icon` en `src-tauri/tauri.conf.json`. Al cambiar el SVG, [regenera los iconos](../06-desarrollo/comandos.md) y vuelve a compilar la aplicación.

| Actor o proceso | Entrada base | Responsabilidad |
|---|---|---|
| Persona que edita | Ventana `main`, `#home` y `main` | Selecciona rutas, modifica el modelo y decide qué guardar |
| Misma persona en navegador | `src/index.html` | Prueba la interfaz con JSON y almacenamiento local |
| Proceso Tauri | `src-tauri/src/lib.rs::run` | Diálogos, sistema de archivos, apertura de la última exportación y actualizaciones firmadas |

No hay cuentas, sesiones de servidor, roles diferenciados ni prefijos HTTP. Los motores son destinos de generación. El código de la aplicación no se conecta a una instancia ni ejecuta las sentencias.

```mermaid
graph TB
  U[Persona] --> UI[WebView o navegador]
  UI --> A[Eventos y acciones de main.js]
  A --> D[Proyecto db y validaciones]
  D --> L[Lienzo y grupos]
  D --> P[Programación]
  P --> L
  D --> E[Exportadores]
  D --> S[Guardado]
  E --> I[IPC de Tauri]
  S --> I
  I --> R[workspace.rs]
  R --> F[Archivos y diálogos del sistema]
  S --> B[localStorage en modo web]
  E --> C[Descarga en navegador]
```

| Concepto | Identidad y alcance |
|---|---|
| Espacio | Ruta de carpeta registrada, contiene proyectos directos |
| Proyecto | `name` y `engine` con colecciones `tables`, `refs`, `groups` y `programs` |
| Tabla y columna | IDs estables, coordenadas de tabla y atributos de columna |
| Relación | IDs de columnas `from` y `to`, cardinalidad y desplazamientos |
| Grupo | `members` de tablas, nombre y color, marco calculado |
| Programa | `kind`, código, firma o eventos y estado habilitado |
| Exportación | Archivo derivado de una selección. El documento editable sigue siendo el proyecto |

```text
src/
  index.html, styles.css, main.js
  workspaces.js, updates.js, types.js, shortcuts.js
  groups.js, layout.js, program-draw.js
  programs.js, parameters.js, sql-editor.js
  export-dialog.js, program-export.js, image-export.js, pdf-layout.js
  assets/engines/, vendor/
src-tauri/
  Cargo.toml, Cargo.lock, build.rs, tauri.conf.json, tauri.release.conf.json
  capabilities/default.json, icons/
  src/main.rs, src/lib.rs, src/workspace.rs, src/updates.rs
tools/
  editor.mjs, build-editor.mjs, pdf.mjs, build-pdf.mjs
  release-version.mjs, update-manifest.mjs
  native-release-version.mjs, native-update-manifest.mjs, release.test.mjs
  windows.nsi, package-linux.sh, package-macos.sh, signer/
  program-export.test.mjs, pdf-layout.test.mjs, release-version.test.mjs, updates.test.mjs
.github/workflows/desktop.yml
```

La ventana comparte un único proyecto activo. Los scripts de `src/index.html` comparten ámbito global y se cargan con `defer` en orden. Rust guarda contenido y filtra rutas. La semántica del esquema vive en JavaScript. Véanse [capas](capas.md) y [modelos](../03-datos/modelos.md).
