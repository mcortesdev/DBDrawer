# DBDrawer

<!-- codebase-memory-mcp:start -->
For structural codebase exploration, use the installed `codebase-memory` skill.
<!-- codebase-memory-mcp:end -->

## Mantener la documentación en cada cambio

Estas instrucciones se aplican a todo el repositorio. En cada tarea que modifique el proyecto, revisa el impacto documental y actualiza las guías afectadas en la misma tarea. Antes de terminar, comprueba que la documentación refleje el comportamiento implementado. Si solo cambian el formato, la redacción o archivos generados y las guías siguen vigentes, evita ediciones innecesarias.

Usa la skill local [`$update-documentation`](.agents/skills/update-documentation/SKILL.md) en cada tarea que modifique el proyecto. Si no aparece en el catálogo de la sesión, lee directamente el archivo enlazado. Aplica su mapa de archivos y su lista de cierre. Mantén el mapa al día cuando cambien los módulos.

### Qué revisar

| Cambio | Documentación afectada dentro de `docs/` |
|---|---|
| Arranque, configuración, dependencias o compilación | `01-arquitectura/` y `06-desarrollo/` |
| Acciones, diálogos, eventos o atajos | Módulo de `02-modulos/` y `04-rutas-api/rutas-web.md` |
| Modelos, persistencia o compatibilidad | `03-datos/` y módulo correspondiente |
| Comandos o permisos de Tauri | `04-rutas-api/rutas-api.md` y `03-datos/almacenamiento.md` |
| Servicios, exportadores o integraciones | `05-servicios/overview.md` y módulos consumidores |
| Pruebas o integración continua | `06-desarrollo/comandos.md` y requisitos de instalación afectados |

### Comprobaciones de DBDrawer

- En `src/main.js`, identifica el módulo por la función modificada y sus consumidores. Contrasta en el código las llamadas dinámicas, como `data-action`, `invoke` y callbacks.
- Si cambia un motor, revisa catálogos, editor, validadores, exportación SQL y ejemplo.
- Si cambia la geometría, comprueba el lienzo, la vista previa y las salidas SVG, PNG y PDF.
- Si cambia un comando de Tauri, compara argumentos y respuesta de `invoke` con el registro en `generate_handler!`, permisos, errores y cancelación.
- Distingue escritorio y navegador al documentar rutas, descargas, conflictos de archivos y notificaciones.

### Antes de cerrar la tarea

1. Revisa el diff y los archivos nuevos. Distingue tus cambios de los preexistentes.
2. Escribe en español y Markdown. Documenta solo lo implementado y verificado. Actualiza tablas, diagramas, capturas y ejemplos afectados. Enlaza las explicaciones compartidas y evita secretos o datos privados.
3. Revisa la [guía de uso](README.md), el [índice técnico](docs/README.md) y el [índice de módulos](docs/02-modulos/README.md). Al crear o retirar módulos, actualiza ambos índices y el mapa de archivos. Sigue la plantilla de la guía de mantenimiento e incluye cómo extender cada módulo.
4. Verifica los enlaces relativos y usa `git check-ignore` para detectar documentos o recursos excluidos. Ejecuta las [pruebas pertinentes](docs/06-desarrollo/comandos.md).
5. Indica en la respuesta final qué documentación actualizaste o por qué seguía vigente, qué verificaste y qué quedó pendiente.
