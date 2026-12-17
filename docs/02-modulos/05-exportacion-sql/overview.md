# 5. Exportación SQL

## Descripción

Genera el esquema y las rutinas seleccionadas para el motor activo.

## Acceso

Exportar → SQL.

### 5.1 Seleccionar objetos

- **Ruta** Contenido → Tablas y Programación
- **Handler** Export::selected y Export::render_preview
- **Modelo** Copia filtrada del proyecto
- **Descripción** La vista previa permite copiar el texto. Revisa el código de las rutinas si excluyes tablas, ya que sus cuerpos pueden seguir mencionándolas.

### 5.2 Guardar el script

- **Ruta** Exportar → elegir destino
- **Handler** sql y Export::save en export.rs
- **Modelo** Tablas, claves, referencias y rutinas activas con cuerpo
- **Descripción** MySQL y MariaDB conservan las etiquetas de ENUM con sus mayúsculas y comillas escapadas. Las restricciones UNIQUE compuestas conservan el orden de las columnas. MySQL y MariaDB generan también los índices ordinarios, el método de índice, AUTO_INCREMENT y las opciones de tabla de la [importación](../08-importacion-sql/overview.md). Se emite UNIQUE una sola vez si la columna se marcó como única o es el origen de una relación 1:1. SQLite incluye las referencias en CREATE TABLE. Los otros motores las añaden después con ALTER TABLE. Las funciones preceden a los procedimientos y triggers.

## Cómo extender

1. Revisa el [flujo del editor](../../01-arquitectura/nativa.md#salidas-y-límites) y los archivos indicados.
2. Añade casos de prueba por dialecto y compara el archivo con la vista previa.
3. Ejecuta las [pruebas pertinentes](../../06-desarrollo/comandos.md).

## Archivos clave

```text
native/src/export.rs
native/src/model.rs
```
