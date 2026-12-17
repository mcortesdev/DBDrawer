# Módulo 01 — Espacios y proyectos

## Descripción

Registro de carpetas, apertura, copias y guardado.

## Acceso

#home, la marca de DBDrawer y el botón Nuevo de la barra lateral. La vista de espacios requiere Tauri. Usuario local, sin middleware HTTP. Consulta el [mapa de acciones](../../04-rutas-api/rutas-web.md).

### 1.1 Espacios

- **Ruta** `spaceOpen / spaceNew` → #home
- **Handler** `initWorkspaces, chooseSpace, showSpaces`
- **Modelo** `Space, workspaces.json`
- **Descripción** Desde la raíz se registra una carpeta existente o se crea una subcarpeta. Dentro del espacio, los mismos botones importan JSON o crean un proyecto. Quitar de recientes conserva los archivos.

### 1.2 Abrir y crear

- **Ruta** `open / new / demo` → selector de motor
- **Handler** `openFile, parseProject, newProject, createProject`
- **Modelo** `Document, db`
- **Descripción** La apertura valida el JSON antes de sustituir el documento. En escritorio, el ejemplo y la importación de JSON pasan por Guardar una copia. El nombre mostrado se puede cambiar sin mover el archivo.

### 1.3 Autoguardado y conflictos

- **Ruta** `save / copyFile / #saved` → estado del proyecto
- **Handler** `saveCurrent, saveToDisk, readyToSwitch`
- **Modelo** `currentFile, pending, writeError`
- **Descripción** La cola compara la última cadena guardada con el archivo. Si no coincide se conserva el original y se ofrece una copia. El cierre espera la cola y ante error permite guardar copia o descartar.

### 1.4 Actualizaciones de escritorio

- **Ruta** Al iniciar o desde `#checkUpdate` en la pantalla de espacios.
- **Handler** `initUpdates`, `check_update` e `install_update`.
- **Modelo** Versión del paquete local y actualización disponible en memoria. Las notas se pueden desplegar en el aviso y se muestran de nuevo antes de confirmar la instalación.
- **Descripción** La consulta automática es silenciosa sin novedades o sin conexión. La búsqueda manual informa del resultado. «Más tarde» oculta el aviso. «Actualizar» pide confirmación, espera las escrituras y bloquea la instalación si hay problemas de guardado. La descarga muestra progreso cuando se conoce el tamaño. Durante la instalación se evita el cierre de la ventana. Ante un fallo se puede repetir la búsqueda.

## Flujo

```mermaid
stateDiagram-v2
  [*] --> Espacios
  Espacios --> Proyectos: seleccionar carpeta
  Espacios --> Editor: abrir suelto
  Proyectos --> Editor: abrir o crear
  Editor --> Guardando: commit
  Guardando --> Editor: persistido
  Guardando --> Conflicto: error
  Conflicto --> Editor: guardar copia
  Editor --> Espacios: marca sin carpeta activa
```

## Cómo extender

1. Añade los controles en `index.html` y enlázalos en `initWorkspaces`. Conserva `generation` para descartar respuestas antiguas.
2. Si cambia el acceso a disco, adapta `workspace.rs`, `lib.rs` y la tabla de IPC.
3. Prueba un archivo suelto, una carpeta ausente, modificación externa y cancelación.

## Archivos clave

```text
src/workspaces.js
src/updates.js
src-tauri/src/updates.rs
src/main.js
src/index.html
src-tauri/src/workspace.rs
src-tauri/src/lib.rs
```
