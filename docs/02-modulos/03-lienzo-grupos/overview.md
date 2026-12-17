# 3. Lienzo y grupos

## Descripción

Presenta las tablas y rutinas en una escena navegable.

## Acceso

Abre un proyecto o el ejemplo.

### 3.1 Mover y organizar

- **Ruta** Selección por arrastre → mover o agrupar
- **Handler** canvas.rs, toolbar.rs y Project::arrange
- **Modelo** Selección de Drawer, posiciones y Group.members
- **Descripción** Un grupo reúne tablas bajo un nombre y un color. Cada tabla pertenece como máximo a un grupo. El doble clic en la cabecera edita el grupo. La organización automática puede dejar cruces.

### 3.2 Ajustar una línea

- **Ruta** Arrastrar una relación o hacer clic para editarla
- **Handler** Project::scene en canvas.rs y dibujo en diagram.rs
- **Modelo** Link.offset y columnas de cada extremo
- **Descripción** El trazado se puede desplazar sin cambiar las referencias. Las dependencias discontinuas de las rutinas se calculan aparte.

### 3.3 Identificar tablas conectadas

- **Ruta** Clic en una tabla del lienzo o de la lista Tablas
- **Handler** Project::focus, Project::build_scene y diagram::table
- **Modelo** Selección de Drawer y extremos de Link. El resaltado es temporal.
- **Descripción** La selección aparece en violeta. Las tablas conectadas directamente aparecen en turquesa, con un icono de enlace en la lista. Las filas de claves foráneas se marcan en turquesa y las de destino en dorado si no son también foráneas. El minimapa distingue la selección y sus vecinos. Al seleccionar varias tablas se combinan sus relaciones entrantes y salientes. Solo las seleccionadas se mueven o agrupan. Un clic en el fondo limpia la selección.

### 3.4 Encuadrar desde el panel lateral

- **Ruta** Tablas → clic en el nombre de una tabla
- **Handler** Drawer::table_entries y Scene::selection_view
- **Modelo** Selección, zoom y desplazamiento de la pestaña activa.
- **Descripción** Durante 360 ms el lienzo centra la tabla elegida y ajusta el zoom para incluir las tablas conectadas directamente en ambos sentidos y los recorridos de sus relaciones. Reserva espacio para la barra inferior y el minimapa. El ajuste inicial va del 3 % al 115 %. Si la tabla está aislada, se encuadra por sí sola. Puedes mover la vista y volver a pulsar el mismo nombre para repetir el ajuste. Seleccionar directamente en el lienzo mantiene la vista.

### 3.5 Navegar con la rueda

- **Ruta** Puntero sobre el lienzo → rueda del ratón
- **Handler** wheel_input y Drawer::canvas
- **Modelo** Zoom y desplazamiento locales a la pestaña. ViewTransition guarda el inicio y destino temporales.
- **Descripción** La rueda desplaza en vertical y Shift + rueda en horizontal. Ctrl + rueda ajusta el zoom alrededor del cursor con la velocidad configurada. Ctrl tiene prioridad sobre Shift. Usar la rueda o iniciar un arrastre interrumpe el encuadre. Si eliges otra tabla durante la animación, el nuevo recorrido comienza desde la vista actual.

## Cómo extender

1. Revisa el [flujo del editor](../../01-arquitectura/nativa.md#lectura-del-diagrama) y los archivos indicados.
2. Comprueba el área de clic, los extremos de las curvas, el minimapa y los tres formatos gráficos.
3. Ejecuta las [pruebas pertinentes](../../06-desarrollo/comandos.md).

## Archivos clave

```text
native/src/canvas.rs
native/src/diagram.rs
native/src/toolbar.rs
native/src/model.rs
```
