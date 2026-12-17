# 6. Exportación visual

## Descripción

Exporta el diagrama completo o una selección de elementos.

## Acceso

Exportar → PNG, SVG o PDF.

### 6.1 Filtrar el diagrama

- **Ruta** Contenido → Tablas, Programación y Grupos
- **Handler** Export::selected y diagram en export.rs
- **Modelo** Escena del proyecto filtrado
- **Descripción** El recuadro de un grupo se elige por separado de sus tablas. El fondo oscuro es opcional. El minimapa y los controles interactivos quedan fuera.

### 6.2 Paginar y guardar

- **Ruta** PDF → tamaño, orientación y distribución → Exportar
- **Handler** Export::layout y Export::pdf
- **Modelo** A3, A4, Carta u Oficio. Una página o mosaico.
- **Descripción** La vista previa y el documento usan el mismo cálculo de páginas. El límite es de 500 páginas en PDF y de 50 millones de píxeles en PNG. JSON guarda siempre el proyecto completo.

## Cómo extender

1. Revisa el [flujo del editor](../../01-arquitectura/nativa.md#diálogos-configuración-y-exportación) y los archivos indicados.
2. Compara posiciones de tarjetas, claves, líneas y textos entre lienzo y archivo.
3. Ejecuta las [pruebas pertinentes](../../06-desarrollo/comandos.md).

## Archivos clave

```text
native/src/export.rs
native/src/diagram.rs
native/src/canvas.rs
```
