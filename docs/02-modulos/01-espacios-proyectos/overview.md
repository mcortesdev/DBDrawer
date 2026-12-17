# 1. Espacios y proyectos

## Descripción

Administra carpetas recientes y proyectos locales.

## Acceso

Inicio o clic en el logo de DBDrawer.

### 1.1 Abrir proyecto

- **Ruta** Espacios de trabajo → Abrir carpeta → seleccionar un proyecto
- **Handler** Drawer::open y Drawer::load en storage.rs
- **Modelo** Prefs.folders y Project
- **Descripción** La lista muestra archivos .dbdrawer del primer nivel. Abrir un proyecto restablece el historial, la selección y el encuadre. Quitar una carpeta de recientes conserva sus archivos.

### 1.2 Crear proyecto

- **Ruta** Nuevo proyecto → elegir motor → Crear proyecto
- **Handler** Panel::New en edit.rs y selector de engines.rs
- **Modelo** Nombre y motor predeterminado de Prefs
- **Descripción** El editor crea un documento vacío. Ver ejemplo carga la tienda en memoria. La carpeta activa se propone en el primer guardado.

## Cómo extender

1. Revisa el [flujo del editor](../../01-arquitectura/nativa.md#espacios-de-trabajo-y-elección-del-motor) y los archivos indicados.
2. Prueba abrir, cancelar, guardar una copia y detectar cambios externos.
3. Ejecuta las [pruebas pertinentes](../../06-desarrollo/comandos.md).

## Archivos clave

```text
native/src/welcome.rs
native/src/storage.rs
native/src/engines.rs
native/src/edit.rs
```
