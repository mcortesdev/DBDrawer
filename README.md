# <img src="native/assets/icons/dbdrawer.svg" alt="" width="32" height="32"> DBDrawer

Editor de escritorio para diseñar esquemas de bases de datos. Trabaja con archivos locales y genera SQL, diagramas y copias JSON. La aplicación está escrita en Rust y usa egui sobre OpenGL.

## Primeros pasos

1. Descarga el [instalador](https://github.com/mcortesdev/DBDrawer/releases/latest) para Windows x64, Linux x64 compatible con DEB o macOS Intel y Apple Silicon. Consulta los [requisitos](docs/06-desarrollo/instalacion.md).
2. En **Espacios de trabajo**, elige **Ver ejemplo** para explorar la tienda, **Abrir carpeta** para ver proyectos o **Nuevo proyecto** para elegir un motor.
3. Crea tablas y arrastra entre los puntos de las columnas para relacionarlas. Desde **Código** puedes editar funciones, procedimientos y triggers según el motor.
4. Guarda el proyecto como `.dbdrawer`. Los cambios confirmados se guardan automáticamente una vez asociado el archivo. Para probar cambios sobre un proyecto existente, usa **Guardar copia**.
5. En **Exportar**, elige SQL, PNG, SVG o PDF y revisa la selección en la vista previa. JSON incluye el proyecto completo. DBDrawer no ejecuta el SQL.

Los motores disponibles son PostgreSQL, MySQL, MariaDB, SQLite, SQL Server y Supabase. En **Configuración** puedes cambiar el motor predeterminado, el lienzo y los atajos.

## Navegar por el lienzo

Pulsa una tabla en el panel lateral para centrarla y ver sus conexiones directas con una transición suave. Usa la rueda para desplazarte en vertical, **Shift + rueda** para moverte en horizontal y **Ctrl + rueda** para acercar o alejar la vista sobre el cursor.

## Archivos y pestañas

En **Archivos** puedes elegir una carpeta, filtrar sus diagramas y abrirlos en pestañas. Pulsa el logo para volver al inicio sin cerrarlas. El punto dorado indica cambios pendientes. Al guardar por primera vez se propone la carpeta de trabajo o la primera carpeta reciente disponible.

## Importar desde SQL

Pulsa **Importar SQL** en la barra superior, selecciona el motor y pega el texto o abre un archivo `.sql`. Pulsa **Analizar SQL** para revisar las tablas, las relaciones y las advertencias. **Crear diagrama** abre otra pestaña. En MySQL y MariaDB se conservan los autoincrementos, los índices, las claves únicas compuestas y las opciones de almacenamiento compatibles. Guarda el resultado como `.dbdrawer`.

Consulta el [ejemplo y los límites del importador](docs/02-modulos/08-importacion-sql/overview.md). El archivo SQL original se conserva.

## Actualizaciones

La aplicación busca versiones al iniciar. En **Configuración → Actualizaciones** puedes consultar las notas y elegir **Instalar y reiniciar**. Si usas la versión 1, instala la edición nativa manualmente y revisa la [compatibilidad de los archivos](docs/03-datos/migraciones-seeders.md).

## Desarrollo

Desde la raíz, con Rust estable y las herramientas de compilación del sistema, ejecuta

```sh
cargo test --release --locked
cargo run --release --locked
```

El editor se compila con Cargo. Los scripts de publicación usan módulos integrados de Node.js. GitHub Actions genera los tres instaladores y el manifiesto firmado al subir un tag de versión.

[Guía técnica](docs/README.md) · [Uso del editor](docs/01-arquitectura/nativa.md) · [Pruebas y publicación](docs/06-desarrollo/comandos.md)
