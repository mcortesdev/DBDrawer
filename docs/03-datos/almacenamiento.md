# Almacenamiento local

[storage.rs](../../native/src/storage.rs) guarda `native.json` bajo `com.mcortes.dbdrawer` en el directorio de configuración del sistema. Contiene preferencias, atajos y carpetas recientes. Eliminar una carpeta de la lista conserva su contenido.

Cada pestaña conserva su ruta e historial en memoria. El primer guardado usa la [carpeta de trabajo de la pestaña](../02-modulos/01-espacios-proyectos/overview.md). Al abrir un archivo `.dbdrawer`, la aplicación recuerda la ruta y el texto leído. **Guardar copia** pide un destino y asocia el resultado al proyecto. Cancelar deja el destino anterior. Tras un cambio confirmado o una operación de historial, el editor intenta guardar si existe una ruta asociada.

La escritura prepara un archivo temporal en la misma carpeta. Al actualizar el original compara su contenido con la referencia en memoria y rechaza enlaces simbólicos o cambios externos. Si hay conflicto, guarda una copia con otro nombre. No hay bloqueo entre procesos. El historial conserva hasta 60 estados anteriores durante la sesión.

Consulta [compatibilidad](migraciones-seeders.md) y [destinos de exportación](../04-rutas-api/rutas-api.md).
