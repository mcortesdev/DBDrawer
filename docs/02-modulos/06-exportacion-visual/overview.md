# Módulo 06 — Exportación visual

## Descripción

Selección, SVG, PNG y paginación PDF.

## Acceso

Exportar → Imagen o PDF. Ctrl + Shift + X abre Imagen. Ambas vistas comparten selección mientras el diálogo permanece abierto. Usuario local, sin middleware HTTP. Consulta el [mapa de acciones](../../04-rutas-api/rutas-web.md).

### 6.1 Escena filtrada

- **Ruta** `image / data-format=image / data-format=pdf` → selector gráfico
- **Handler** `diagramScene, diagramEdges, groupBounds`
- **Modelo** `nodos, referencias y marcos derivados`
- **Descripción** Parte de las tablas y de la visibilidad de Programación. Permite incluir inactivos. Solo dibuja enlaces entre objetos incluidos y recalcula los marcos. Las coordenadas son del mundo, independientes de la cámara.

### 6.2 SVG y PNG

- **Ruta** `imageFormat / imageScale` → opciones de imagen
- **Handler** `scene.svg, rasterizeDiagram`
- **Modelo** `Blob SVG o PNG`
- **Descripción** El SVG contiene primitivas y texto. PNG rasteriza a 1×, 2× o 3× mediante Canvas. Se bloquean dimensiones mayores de 16 384 píxeles o más de 64 millones de píxeles. Fondo, puntos y marcos son independientes.

### 6.3 PDF

- **Ruta** `pdfPaper / pdfOrientation / pdfMode / pdfScale` → pestaña PDF
- **Handler** `pdfLayout, posterOffset, pdfPreview, diagramPDF, DiagramPDF.create`
- **Modelo** `layout y páginas`
- **Descripción** A4 horizontal por defecto. Las hojas fijas admiten 10 mm de margen, ajuste individual o mosaico con escala automática o manual. Al diagrama conserva una página libre. La vista previa y PDFKit usan las mismas traslaciones y recortes.

### 6.4 Destino

- **Ruta** `submit / open_export` → diálogo nativo y notificación
- **Handler** `download, notifyExport, save_export`
- **Modelo** `LastExport`
- **Descripción** La aplicación propone export junto al proyecto. Tras guardar ofrece abrir archivo o carpeta durante 15 segundos, con pausa por foco o puntero. El navegador usa una descarga.

## Flujo

```mermaid
sequenceDiagram
  participant S as openExport
  participant G as diagramScene
  participant P as pdfLayout
  participant F as PDFKit
  S->>G: IDs y marcos
  S->>P: Escena y papel
  P-->>S: Escala, páginas y márgenes
  S->>G: SVG de vista previa
  S->>F: SVG base y misma distribución
  F-->>S: Blob PDF
```

## Cómo extender

1. Modifica `export-dialog.js` y comparte `diagramScene` para que selección y vista previa coincidan.
2. Para nuevas hojas actualiza `paperSizes` y las pruebas. La escala automática intenta evitar cortes sin garantizarlos. El máximo es 256 páginas.
3. Si modificas `tools/pdf.mjs`, regenera el paquete y renderiza un PDF con textos acentuados, fondo y cuadrícula. La fuente integrada cubre el alfabeto latino.

## Archivos clave

```text
src/export-dialog.js
src/image-export.js
src/pdf-layout.js
tools/pdf.mjs
tools/build-pdf.mjs
tools/pdf-layout.test.mjs
src-tauri/src/workspace.rs
```
