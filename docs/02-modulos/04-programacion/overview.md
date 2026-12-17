# 4. Programación

## Descripción

Modela procedimientos, funciones y triggers con SQL por motor.

## Acceso

Sección Código o tarjeta de rutina.

### 4.1 Editar cuerpo

- **Ruta** Código → nueva rutina o editar una existente
- **Handler** Panel::Program en edit.rs y sql_editor.rs
- **Modelo** Program con kind, code, parameters, returns y enabled
- **Descripción** El editor numera líneas, aplica resaltado y sugiere términos y nombres del proyecto. Una plantilla se puede aplicar con el cuerpo vacío. SQLite solo permite triggers.

### 4.2 Asociar un trigger

- **Ruta** Trigger → tabla y eventos
- **Handler** Project::validate en model.rs y escena en canvas.rs
- **Modelo** tableId, events y timing
- **Descripción** La tabla y los eventos deben ser válidos para el motor. Las dependencias por nombres del código son textuales y pueden incluir comentarios.

## Cómo extender

1. Revisa el [flujo del editor](../../01-arquitectura/nativa.md#diálogos-configuración-y-exportación) y los archivos indicados.
2. Comprueba las plantillas, la validación del motor y el orden de generación SQL.
3. Ejecuta las [pruebas pertinentes](../../06-desarrollo/comandos.md).

## Archivos clave

```text
native/src/edit.rs
native/src/sql_editor.rs
native/src/model.rs
native/src/export.rs
```
