# 1. Espacios y proyectos

## Descripción

Administra carpetas recientes y proyectos locales.

## Acceso

Inicio o clic en el logo de DBDrawer.

### 1.1 Abrir proyecto

- **Ruta** Espacios de trabajo → Abrir carpeta → seleccionar un proyecto
- **Handler** Drawer::open y Drawer::load en storage.rs
- **Modelo** Prefs.folders y Project
- **Descripción** La lista muestra archivos .dbdrawer del primer nivel. Cada diagrama se abre en su propia pestaña. Si el .dbdrawer ya está abierto, se activa su pestaña. Quitar una carpeta de recientes conserva sus archivos.

### 1.2 Crear proyecto

- **Ruta** Nuevo proyecto → elegir motor → Crear proyecto
- **Handler** Panel::New en edit.rs y selector de engines.rs
- **Modelo** Nombre y motor predeterminado de Prefs
- **Descripción** El editor crea un documento vacío. Ver ejemplo carga la tienda en memoria. La carpeta activa se propone en el primer guardado.

### 1.3 Explorar archivos

- **Ruta** Editor → Archivos → nombre del diagrama
- **Handler** Drawer::files_panel, Drawer::refresh_files y Drawer::open
- **Modelo** Carpeta de la pestaña y lista de archivos .dbdrawer
- **Descripción** El panel lateral permite cambiar la carpeta, actualizar la lista y filtrar por nombre. El icono turquesa señala archivos abiertos. El primer guardado propone la carpeta de la pestaña o del espacio activo. Sin espacio activo se propone la carpeta reciente más nueva que siga disponible. Si ninguna existe, decide el selector del sistema.

### 1.4 Cambiar y cerrar pestañas

- **Ruta** Barra superior → nombre o X de la pestaña
- **Handler** Drawer::document_tabs, Drawer::switch_tab, Drawer::close_tab y Panel::Exit
- **Modelo** Tab conserva el documento inactivo, su historial, su ruta y la vista.
- **Descripción** El logo abre el inicio sin cerrar documentos. Una pestaña con cambios permite guardar, descartar o cancelar. Al salir de la aplicación se enumeran las pestañas pendientes. Cancelar un guardado detiene el cierre y mantiene los archivos ya guardados.

## Cómo extender

1. Revisa el [flujo del editor](../../01-arquitectura/nativa.md#espacios-de-trabajo-y-elección-del-motor) y los archivos indicados.
2. Prueba abrir, cancelar, guardar una copia y detectar cambios externos.
3. Ejecuta las [pruebas pertinentes](../../06-desarrollo/comandos.md).

## Archivos clave

```text
native/src/welcome.rs
native/src/storage.rs
native/src/navigation.rs
native/src/titlebar.rs
native/src/engines.rs
native/src/edit.rs
```
