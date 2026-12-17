# 8. Importación SQL

## Descripción

Convierte las definiciones de tablas en un proyecto editable. El análisis es local y no ejecuta las sentencias ni escribe en el archivo de entrada.

## Acceso

Pulsa **Importar SQL** en la barra superior del inicio o del editor. La importación abre otra pestaña y conserva los cambios pendientes de los demás diagramas.

### 8.1 Leer el esquema

- **Ruta** Importar SQL → elegir motor y nombre → pegar texto o abrir un archivo .sql → Analizar SQL.
- **Handler** `Import::file`, `Import::analyze` y `parse`.
- **Modelo** El borrador conserva nombre, motor, texto y resultado provisional. Se aceptan hasta 2 MiB en UTF-8.
- **Descripción** El analizador utiliza el dialecto del motor. Supabase comparte PostgreSQL y MariaDB comparte MySQL. Separa las sentencias por punto y coma y reconoce GO en una línea independiente para SQL Server. Si falla la validación, corrige el texto o el motor y repite el análisis.

```sql
CREATE TABLE clientes (id INT PRIMARY KEY, nombre VARCHAR(100) NOT NULL);
CREATE TABLE pedidos (
    id INT PRIMARY KEY,
    cliente_id INT REFERENCES clientes(id),
    total DECIMAL(10,2)
);
```

### 8.2 Revisar y abrir

- **Ruta** Vista previa → Editar SQL o Crear diagrama.
- **Handler** `Schema::finish`, `Project::validate`, `Project::arrange` y `Drawer::load`.
- **Modelo** Tablas, columnas, tipos, obligatoriedad, claves primarias y referencias simples del [documento](../../03-datos/modelos.md).
- **Descripción** La vista muestra columnas, extremos de relaciones y advertencias. Al confirmar se organiza el lienzo y se marca el nuevo proyecto como pendiente de guardar. Cancelar conserva el proyecto anterior.

## Alcance

Se admiten CREATE TABLE con columnas explícitas y ALTER TABLE ADD para columnas y restricciones compatibles. Las referencias se resuelven después de reunir las tablas. Una clave foránea de origen única o primaria simple produce 1:1. Las demás compatibles producen 1:N. Se aceptan claves primarias compuestas, pero el destino debe ser una primaria simple o una columna UNIQUE indicada expresamente. Si REFERENCES omite la columna, se busca la primaria simple. Se avisa si se omiten referencias incompatibles.

En MySQL y MariaDB se conservan UNSIGNED, AUTO_INCREMENT, ENGINE, DEFAULT CHARSET, COLLATE y ROW_FORMAT. Se leen índices KEY y restricciones UNIQUE simples o compuestas con el orden de sus columnas y sus métodos BTREE o HASH. Una clave UNIQUE compuesta no vuelve únicas sus columnas por separado. ALTER TABLE MODIFY actualiza el tipo, la obligatoriedad y el autoincremento. Se admite el contador AUTO_INCREMENT en CREATE TABLE y después de una coma en el ALTER de phpMyAdmin.

En MySQL y MariaDB las columnas ENUM conservan el orden, las mayúsculas y la puntuación de sus valores. Las cuentas de DEFINER con usuario y servidor entre comillas invertidas se leen sin alterar las sentencias posteriores. Si phpMyAdmin elimina una tabla provisional con DROP TABLE IF EXISTS y define una vista del mismo nombre, se excluye esa tabla del diagrama. No se importan las vistas ni los triggers.

Los nombres de esquema se eliminan y los nombres de tabla resultantes deben ser únicos. Los identificadores y tipos deben cumplir las reglas del editor. No se conservan registros, valores por defecto, acciones en cascada ni rutinas. Revisa las advertencias antes de guardar o volver a exportar.

## Cómo extender

1. Añade la variante del analizador al tratamiento de columnas, restricciones u operaciones ALTER.
2. Comprueba que el modelo pueda conservarla y que la [exportación SQL](../05-exportacion-sql/overview.md) pueda representarla.
3. Añade casos por dialecto y prueba una importación del SQL exportado.

## Archivos clave

```text
native/src/titlebar.rs
native/src/import_sql.rs
native/src/edit.rs
native/src/model.rs
native/src/export.rs
```
