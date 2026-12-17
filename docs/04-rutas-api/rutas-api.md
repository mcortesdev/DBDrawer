# Operaciones del sistema

La aplicación llama directamente a Rust desde los controles de egui. No expone un servidor HTTP ni una interfaz de comandos de Tauri.

| Acción | Implementación y errores |
|---|---|
| Abrir o guardar | [storage.rs](../../native/src/storage.rs) usa rfd y el sistema de archivos. Cancelar el selector no reemplaza el proyecto. Si el original cambió, se puede guardar una copia. |
| Exportar | [Export::save](../../native/src/export.rs) sugiere la subcarpeta export si existe un proyecto asociado. Rechaza extensiones incompatibles y devuelve la ruta al guardar. |
| Abrir resultado | [main.rs](../../native/src/main.rs) usa open para solicitar al sistema que abra el archivo o su directorio desde el aviso de exportación. |
| Instalar actualización | [updates.rs](../../native/src/updates.rs) verifica el manifiesto y la descarga antes de ejecutar el instalador de la plataforma. Una instalación fallida devuelve el control a Configuración. |

Véanse [almacenamiento](../03-datos/almacenamiento.md) y [servicios](../05-servicios/overview.md).
