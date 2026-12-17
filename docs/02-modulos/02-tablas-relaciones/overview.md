# 2. Tablas y relaciones

## Descripción

Define columnas, claves y referencias entre tablas.

## Acceso

Panel Tablas o barra flotante del lienzo.

### 2.1 Editar tabla

- **Ruta** Nueva tabla o doble clic en una tarjeta
- **Handler** Panel::Table en edit.rs y Project::validate
- **Modelo** Table, Column y catálogo types del motor
- **Descripción** El diálogo permite editar nombre, color y columnas. En MySQL y MariaDB se admite escribir un tipo como `ENUM('Activo','Pausa')` en el campo Tipo. En estos motores se elige una columna numérica indexada para AUTO_INCREMENT. Las claves únicas compuestas se muestran debajo de las columnas. Al borrar una de sus columnas se descarta la restricción completa. La casilla Única aplica UNIQUE a la columna individual. El tipo y las restricciones se validan antes de confirmar.

Pulsa el nombre de una tabla en el panel lateral para centrarla y [ver sus conexiones directas](../03-lienzo-grupos/overview.md#33-identificar-tablas-conectadas).

### 2.2 Relacionar columnas

- **Ruta** Nueva relación, arrastre entre puertos o clic en una línea
- **Handler** Project::connect y Project::prune en model.rs
- **Modelo** Link con from, to, kind y offset
- **Descripción** El destino de 1:1 y 1:N puede ser una clave primaria simple o una columna única. Las relaciones 1:1 y 1:N admiten una salida por columna y requieren tipos compatibles. N:M necesita dos claves primarias simples y crea una tabla intermedia con dos referencias.

## Cómo extender

1. Revisa el [flujo del editor](../../01-arquitectura/nativa.md#lectura-del-diagrama) y los archivos indicados.
2. Revisa la prueba junction, la edición de líneas y las restricciones del SQL exportado.
3. Ejecuta las [pruebas pertinentes](../../06-desarrollo/comandos.md).

## Archivos clave

```text
native/src/edit.rs
native/src/model.rs
native/src/canvas.rs
native/src/export.rs
```
