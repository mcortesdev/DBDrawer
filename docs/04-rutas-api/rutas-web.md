# Eventos de la interfaz nativa

Los controles de egui y los atajos se procesan en [Drawer](../../native/src/main.rs). Los atajos del editor se omiten en el inicio, con un diálogo abierto o si la interfaz solicita entrada de teclado.

| Evento | Responsable | Resultado |
|---|---|---|
| Abrir carpeta o ejemplo | welcome.rs y storage.rs | Actualiza la lista de archivos o carga el ejemplo en memoria. |
| Cambiar sección o filtrar | navigation.rs | Presenta tablas, enlaces o rutinas. |
| Seleccionar, conectar o mover | canvas.rs y toolbar.rs | Cambia la vista o confirma modificaciones del documento. |
| Editar y guardar | edit.rs y model.rs | Valida el borrador. Si hay un error se mantiene el diálogo. |
| Exportar | export.rs | Genera una vista previa y solicita destino. |
| Buscar actualizaciones | settings.rs y updates.rs | Consulta GitHub en segundo plano. |

Consulta [los módulos](../02-modulos/README.md) y las [operaciones del sistema](rutas-api.md).
