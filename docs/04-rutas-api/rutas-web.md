# Eventos de la interfaz nativa

Los controles de egui y los atajos se procesan en [Drawer](../../native/src/main.rs). Los atajos del editor se omiten en el inicio, con un diálogo abierto o si la interfaz solicita entrada de teclado.

| Evento | Responsable | Resultado |
|---|---|---|
| Barra de título | titlebar.rs y main.rs | Mueve, redimensiona, minimiza, maximiza o solicita cerrar la ventana. |
| Pestañas | titlebar.rs, storage.rs y edit.rs | Activa o cierra documentos independientes y comprueba cambios pendientes. |
| Importar SQL | titlebar.rs, import_sql.rs y edit.rs | Analiza un borrador y solo carga el diagrama nuevo al confirmar. |
| Abrir carpeta o ejemplo | welcome.rs y storage.rs | Actualiza la lista de archivos o carga el ejemplo en memoria. |
| Cambiar sección o filtrar | navigation.rs | Presenta tablas, enlaces, rutinas o archivos de la carpeta. |
| Rueda sobre el lienzo | canvas.rs | Desplaza en vertical, en horizontal con Shift o ajusta el zoom con Ctrl. Interrumpe el encuadre animado. |
| Clic en la lista de tablas | navigation.rs y canvas.rs | Centra la tabla y encuadra las relaciones directas de entrada y salida sin cambiar posiciones. |
| Seleccionar, conectar o mover | canvas.rs y toolbar.rs | La selección resalta las relaciones directas en el lienzo, la lista y el minimapa. Mover o conectar modifica el documento. |
| Editar y guardar | edit.rs y model.rs | Valida el borrador. Si hay un error se mantiene el diálogo. |
| Exportar | export.rs | Genera una vista previa y solicita destino. |
| Buscar actualizaciones | settings.rs y updates.rs | Consulta GitHub en segundo plano. |

Consulta [los módulos](../02-modulos/README.md) y las [operaciones del sistema](rutas-api.md).
