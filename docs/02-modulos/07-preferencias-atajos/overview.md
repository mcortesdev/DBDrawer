# 7. Preferencias y atajos

## Descripción

Controla el comportamiento del editor y la consulta de versiones.

## Acceso

Configuración desde Espacios de trabajo o la barra lateral.

### 7.1 Configurar el editor

- **Ruta** General y lienzo o Atajos de teclado → Guardar
- **Handler** settings::show, settings::normalized y Prefs::store
- **Modelo** Motor, cuadrícula, ajuste, tipos, minimapa, zoom y doce combinaciones
- **Descripción** La velocidad del zoom se aplica a Ctrl + rueda en el lienzo. Los gestos de la rueda son fijos. Se admiten teclas solas o con Ctrl. Los conflictos y las teclas inválidas impiden guardar. Restablecer repone los atajos del borrador. Cancelar descarta las modificaciones.

### 7.2 Actualizar DBDrawer

- **Ruta** Actualizaciones → Buscar actualizaciones → Instalar y reiniciar
- **Handler** Updates::search y Updates::start_install
- **Modelo** Versión y notas en memoria, manifiesto firmado
- **Descripción** La búsqueda también se inicia al abrir la aplicación. Al instalar se guardan los ajustes. Los cambios sin guardar en cualquier pestaña bloquean la instalación.

## Cómo extender

1. Revisa el [flujo del editor](../../01-arquitectura/nativa.md#actualizaciones-nativas) y los archivos indicados.
2. Si añades un atajo, revisa SHORTCUTS, la carga de preferencias, las filas de Configuración y Drawer::action.
3. Ejecuta las [pruebas pertinentes](../../06-desarrollo/comandos.md).

## Archivos clave

```text
native/src/storage.rs
native/src/settings.rs
native/src/main.rs
native/src/updates.rs
```
