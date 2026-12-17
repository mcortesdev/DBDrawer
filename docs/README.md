# DBDrawer · Guía técnica

La [implementación nativa en Rust](01-arquitectura/nativa.md) se desarrolla en paralelo. Se conservan el [consumo de referencia](06-desarrollo/consumo-1.0.1.md) y la [comparación nativa](06-desarrollo/consumo-nativo.md). Las guías anteriores describen la implementación Tauri.

DBDrawer es un editor local de esquemas que usa Tauri 2, Rust y una interfaz HTML, CSS y JavaScript para guardar proyectos JSON y generar SQL o diagramas.

## Índice por tarea

Para la edición Rust, consulta [actualizaciones nativas](01-arquitectura/nativa.md#actualizaciones-nativas) y [publicación por tag](06-desarrollo/comandos.md#integración-continua).

| Capa | Documento | Qué resuelve |
|---|---|---|
| 01 | [Arquitectura](01-arquitectura/overview.md) | Actores, arranque y límites del proceso |
| 01 | [Capas](01-arquitectura/capas.md) | Secuencias de guardado y exportación |
| 01 | [Stack](01-arquitectura/stack.md) | Versiones resueltas, recursos locales y entorno |
| 02 | [Mapa de módulos](02-modulos/README.md) | Dónde cambiar cada comportamiento |
| 03 | [Modelos](03-datos/modelos.md) | Contrato de proyecto e invariantes |
| 03 | [Compatibilidad y ejemplo](03-datos/migraciones-seeders.md) | Apertura de proyectos anteriores y datos de tienda |
| 03 | [Almacenamiento](03-datos/almacenamiento.md) | Archivos, preferencias, colas y conflictos |
| 04 | [Acciones de interfaz](04-rutas-api/rutas-web.md) | Eventos, botones, gestos y atajos |
| 04 | [API nativa](04-rutas-api/rutas-api.md) | Comandos IPC, parámetros, permisos y respuestas |
| 05 | [Servicios](05-servicios/overview.md) | Funciones compartidas e integraciones |
| 06 | [Instalación](06-desarrollo/instalacion.md) | Ejecutar el escritorio y la vista web |
| 06 | [Convenciones](06-desarrollo/convenciones.md) | Reglas de cambios y errores frecuentes |
| 06 | [Comandos](06-desarrollo/comandos.md) | Pruebas, empaquetado y CI |

## Módulos

| Módulo | Alcance |
|---|---|
| [01 · Espacios y proyectos](02-modulos/01-espacios-proyectos/overview.md) | Registro de carpetas, apertura, copias y guardado |
| [02 · Tablas y relaciones](02-modulos/02-tablas-relaciones/overview.md) | Columnas, tipos, claves y tablas intermedias |
| [03 · Lienzo y grupos](02-modulos/03-lienzo-grupos/overview.md) | Geometría, selección, trazado y organización |
| [04 · Programación](02-modulos/04-programacion/overview.md) | Rutinas, triggers, firmas, Monaco y dependencias |
| [05 · Exportación SQL](02-modulos/05-exportacion-sql/overview.md) | Selección, DDL y diferencias por motor |
| [06 · Exportación visual](02-modulos/06-exportacion-visual/overview.md) | Selección, SVG, PNG y paginación PDF |
| [07 · Preferencias y atajos](02-modulos/07-preferencias-atajos/overview.md) | Ajustes por dispositivo y asignación de teclas |

## Lectura del grafo

Corte previo a esta documentación, 16 de diciembre de 2026. Índice completo de `codebase-memory`, proyecto `C-dev-DBDrawer`. El recuento describe el análisis estático y no mide ejecuciones.

| Medida | Valor |
|---|---:|
| Archivos procesados por el indexador | 38 |
| Nodos de tipo File / Function | 31 / 268 |
| Nodos / aristas | 499 / 1 807 |
| Aristas CALLS | 602 |
| Archivos con llamadas sin resolver | 18 |
| Análisis parcial / inutilizable | 1 / 0 |

El análisis parcial correspondía al README raíz. Tras corregirlo y añadir las guías, la segunda indexación procesó 60 archivos y registró 744 nodos y 2 427 aristas, sin análisis parciales ni inutilizables. Quedaron 18 archivos con llamadas sin resolver.

Para verificar los enlaces dinámicos, sigue `data-action` hasta `actions` y cada `invoke` hasta `generate_handler!`. El índice omite artefactos y dependencias. Para repetir el recuento, consulta [Comandos](06-desarrollo/comandos.md).

## Puntos críticos

| Símbolo | CALLS entrantes | Riesgo al modificarlo |
|---|---:|---|
| `$` | 47 | Resuelve selectores de toda la interfaz, incluidos los formularios que se reemplazan |
| `esc` | 25 | Protege el marcado HTML y SVG al mostrar contenido de proyectos |
| `icon` | 20 | Usa el diccionario de trazados compartido con la exportación |
| `btn` | 18 | Conecta botones con el despachador y los atajos |
| `modal` | 15 | Distingue error, cancelación y cierre tras operaciones asíncronas |
| `height` | 14 | Afecta posiciones, grupos, selección y recorte de imágenes |
| `commit` | 11 | Coordina historial, renderizado y persistencia |
| `render` | 11 | Reconstruye lista, tarjetas y dependencias derivadas |
| `fit` | 11 | Recalcula zoom y traslación al cambiar de vista |
| `owner` | 9 | Resuelve la tabla de una columna para validar y dibujar referencias |

Todos están en `src/main.js` salvo `height` en `src/layout.js`. La persistencia nativa merece revisión aparte por su efecto sobre archivos del usuario.

## Mantenimiento

- Codex sigue [AGENTS.md](../AGENTS.md) y su [skill de actualización](../.agents/skills/update-documentation/SKILL.md).
- Cursor usa su [regla general](../.cursor/rules/docs-sync.mdc), las [comprobaciones de DBDrawer](../.cursor/rules/dbdrawer-docs-sync.mdc) y su [skill de actualización](../.cursor/skills/update-documentation/SKILL.md).
- [Guía de uso y capturas](../README.md)
