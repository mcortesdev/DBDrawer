# Módulo 03 — Lienzo y grupos

## Descripción

Geometría, selección, trazado y organización.

## Acceso

Lienzo #canvas y barra #zoom. Las acciones de grupo operan sobre tablas seleccionadas. Usuario local, sin middleware HTTP. Consulta el [mapa de acciones](../../04-rutas-api/rutas-web.md).

### 3.1 Cámara y selección

- **Ruta** `pointer / hand / fit / panel` → lienzo
- **Handler** `selectArea, paintSelection, scale, fit, view`
- **Modelo** `selected, x, y, zoom`
- **Descripción** El rectángulo selecciona tablas. Mayús, Ctrl o Cmd permiten selección aditiva. El botón central o la mano desplazan la vista. El minimapa recentra al pulsarlo.

### 3.2 Agrupar

- **Ruta** `group / editGroup / ungroup` → marco y listado
- **Handler** `editGroup, positionGroups, groupBounds`
- **Modelo** `Group`
- **Descripción** Crear exige dos tablas libres. Editar admite una. Arrastrar el título mueve las tablas. Desagrupar mantiene las referencias. El panel permite plegar grupos y separa el estado de búsquedas.

### 3.3 Organizar y trazar

- **Ruta** `arrange / editRef` → barra y líneas
- **Handler** `layoutTables, groupedLayout, routes, edgeGeometry, moveEdge`
- **Modelo** `posiciones y Ref.offset`
- **Descripción** La heurística compara distribuciones por tamaño, longitud y cruces. Los grupos se empaquetan por bloques. Mover un tramo almacena desplazamientos relativos. Cambiar extremos o restaurar el recorrido elimina el ajuste.

### 3.4 Historial

- **Ruta** `undo / redo` → barra inferior
- **Handler** `commit, restore, cancelDrag`
- **Modelo** `past, future`
- **Descripción** El movimiento toma una instantánea antes de modificar coordenadas y confirma al soltar. Escape o perder la captura revierte un gesto pendiente.

## Flujo

```mermaid
stateDiagram-v2
  [*] --> Reposo
  Reposo --> Arrastre: pointerdown
  Arrastre --> Arrastre: pointermove
  Arrastre --> Reposo: cancelar o perder captura
  Arrastre --> Reposo: soltar y confirmar si cambió
```

## Cómo extender

1. Mantén `W` y `height` coordinados con las medidas de CSS y `image-export.js`.
2. Si cambias un tramo, actualiza `edgeGeometry`, `moveEdge` y las claves de `offset` admitidas por `validate`.
3. Comprueba zoom, ajuste a cuadrícula, selección múltiple, minimapa y exportación parcial.

## Archivos clave

```text
src/main.js
src/layout.js
src/groups.js
src/styles.css
src/program-draw.js
src/image-export.js
```
