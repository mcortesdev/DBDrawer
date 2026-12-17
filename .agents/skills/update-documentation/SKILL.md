---
name: update-documentation
description: Revisa y actualiza la documentación de DBDrawer con cada cambio del proyecto. Úsala también al auditar las guías, añadir o retirar módulos y comprobar contratos entre la interfaz y Tauri.
---

# Mantener la documentación de DBDrawer

La tarea no termina si `docs/` no refleja el código. Documenta el comportamiento observable en el mismo cambio. El código, la configuración y los contratos verificados tienen prioridad sobre el README y las capturas.

## Contratos compartidos

- Clasifica los cambios de `src/main.js` por función y consumidores. Usa el mapa de abajo para elegir las guías que debes revisar.
- Al modificar motores, contrasta catálogo, editor, validación, ejemplo y SQL generado.
- Al modificar geometría, revisa lienzo, vista previa, SVG, PNG y PDF.
- Sigue cada `invoke` hasta `generate_handler!` y el handler Rust. Verifica argumentos, permisos, respuestas y cancelación. Distingue la descarga web del guardado nativo, incluidos conflictos y notificaciones.
- Enlaza el documento que define cada contrato para evitar explicaciones duplicadas. En el cierre indica qué guías cambiaste o por qué siguen vigentes.

## Estructura

```text
docs/
  README.md
  01-arquitectura/
    overview.md
    capas.md
    stack.md
  02-modulos/
    README.md
    01-espacios-proyectos/overview.md
    02-tablas-relaciones/overview.md
    03-lienzo-grupos/overview.md
    04-programacion/overview.md
    05-exportacion-sql/overview.md
    06-exportacion-visual/overview.md
    07-preferencias-atajos/overview.md
  03-datos/
    modelos.md
    migraciones-seeders.md
    almacenamiento.md
  04-rutas-api/
    rutas-web.md
    rutas-api.md
  05-servicios/
    overview.md
  06-desarrollo/
    instalacion.md
    convenciones.md
    comandos.md
```

## Lista de cierre por tarea

- [ ] Inspecciona el diff y los archivos nuevos. Distingue cambios propios de modificaciones preexistentes.
- [ ] Localiza las funciones afectadas y sus consumidores. Para exploración estructural usa codebase-memory y contrasta en fuente los huecos, `data-action`, `invoke` y callbacks.
- [ ] Determina qué cambia en escritorio y en navegador, incluidas cancelación, errores y compatibilidad.
- [ ] Actualiza el módulo y las capas transversales según las tablas siguientes. Conserva las rutas relativas.
- [ ] Actualiza diagramas, tablas, capturas vigentes y pasos de reproducción afectados. No presentes una prueba simulada como integración nativa.
- [ ] Revisa [índice técnico](../../../docs/README.md), [módulos](../../../docs/02-modulos/README.md) y [guía de uso](../../../README.md).
- [ ] Comprueba enlaces y archivos ignorados con `git check-ignore`. Ejecuta las pruebas relevantes de [comandos](../../../docs/06-desarrollo/comandos.md).
- [ ] Resume qué se verificó y qué no. Si un dato necesario es incierto indica «por confirmar en `ruta`».

## Archivo de código → documento

Las rutas de destino parten de `docs/`. M01 a M07 representan `02-modulos/NN-slug/overview.md` según el árbol.

| Origen | Destino y alcance |
|---|---|
| `src/index.html`, `src/styles.css` | `01-arquitectura/overview.md` si cambia la composición, `04-rutas-api/rutas-web.md` para controles, módulo correspondiente para comportamiento |
| `src/main.js` arranque, commit, restore, render, modal | `01-arquitectura/capas.md`, `05-servicios/overview.md`, `06-desarrollo/convenciones.md` |
| `src/main.js` validate, replaceProject, example | `03-datos/modelos.md` y `03-datos/migraciones-seeders.md`, M01 y M02 |
| `src/main.js` editTable, relation, addJunction, prune | M02, `03-datos/modelos.md`, M05 si cambia el DDL |
| `src/main.js` draw, diagramEdges, eventos y selección | M03, M06, `04-rutas-api/rutas-web.md` |
| `src/main.js` actions, settings, download, notifyExport | `04-rutas-api/rutas-web.md`, M07, M05 o M06 y `03-datos/almacenamiento.md` |
| `src/workspaces.js` | M01, `03-datos/almacenamiento.md`, `04-rutas-api/rutas-api.md` y secuencias de guardado |
| `src/types.js`, `src/assets/engines/` | M02, `03-datos/modelos.md`, `05-servicios/overview.md` y catálogo de motores |
| `src/groups.js`, `src/layout.js` | M03, M06 y geometría en `05-servicios/overview.md` |
| `src/programs.js`, `src/parameters.js` | M04, M05, `03-datos/modelos.md` y compatibilidad de firmas |
| `src/sql-editor.js`, `tools/editor.mjs` | M04, `05-servicios/overview.md` y atajos en `06-desarrollo/comandos.md` |
| `src/program-draw.js` | M03, M04, M05 y M06 por dependencias y flechas |
| `src/export-dialog.js` | M05 y M06, `04-rutas-api/rutas-web.md`, política de selección compartida |
| `src/program-export.js` | M05, `05-servicios/overview.md`, matriz de dialectos y exclusiones |
| `src/image-export.js`, `src/pdf-layout.js`, `tools/pdf.mjs` | M06, `05-servicios/overview.md`, recorte, escala, límites y fuentes |
| `src/shortcuts.js` | M07, `04-rutas-api/rutas-web.md` y `06-desarrollo/comandos.md` |
| `src-tauri/src/main.rs`, `src-tauri/src/lib.rs` | `01-arquitectura/capas.md` y registro en `04-rutas-api/rutas-api.md` |
| `src-tauri/src/workspace.rs` | M01 y salidas M05/M06, `03-datos/almacenamiento.md`, `04-rutas-api/rutas-api.md`, `05-servicios/overview.md` |
| `src-tauri/tauri.conf.json`, `src-tauri/capabilities/*.json` | `01-arquitectura/stack.md`, `04-rutas-api/rutas-api.md` y rutas de almacenamiento |
| `src-tauri/build.rs`, `Cargo.toml` y `Cargo.lock` de src-tauri | `01-arquitectura/stack.md` y `06-desarrollo/instalacion.md` |
| `package.json`, `package-lock.json`, `tools/build-*.mjs` | `01-arquitectura/stack.md`, instalación y comandos de regeneración |
| `tools/*.test.mjs`, pruebas Rust y `.github/workflows/desktop.yml` | `06-desarrollo/comandos.md` y requisitos en `06-desarrollo/instalacion.md` |
| `docs/.gitignore`, `AGENTS.md` y esta skill | Revisar que las guías sean versionables, los índices y el mapeo sigan vigentes |

## Tipo de cambio → información necesaria

| Tipo | Documentar |
|---|---|
| Ruta o acción | Evento, selector, nombre, control de acceso, handler, estados de error |
| Modelo | Campos, ID, invariantes, relaciones, formato anterior y lectura |
| Ajuste | Valor predeterminado, persistencia, restablecimiento, efecto y conflictos |
| Rol o permiso | Actor real, alcance, comprobación y denegación. No inventar roles web. |
| Servicio | Entradas, salidas, efectos y consumidores |
| Disco o destino | Ruta, visibilidad, enlaces simbólicos, creación, colisiones y cancelación |
| Endpoint o IPC | Registro, argumentos, respuesta, campos opcionales y errores |
| Motor o formato | Capacidades, sintaxis, exclusiones, límites y pruebas |
| Dependencia | Versión resuelta, uso local, compilación y licencia cuando corresponda |

## Plantilla de submódulo

```markdown
### N.M Nombre

- **Ruta** nombre de acción → evento y selector o comando IPC
- **Handler** archivo y símbolo
- **Modelo** entidad y campos pertinentes
- **Descripción** Una oración con el comportamiento observable.
```

## Crear o retirar un módulo

1. Para crear, asigna el siguiente NN libre sin renumerar los demás. Crea `docs/02-modulos/NN-slug/overview.md` en español.
2. Usa en orden título, Descripción, Acceso, submódulos N.M, Flujo Mermaid si procede, Cómo extender con pasos numerados y Archivos clave en bloque de rutas. Divide temas extensos dentro del mismo directorio.
3. Para retirar, comprueba consumidores y referencias. Reubica los contratos vigentes y elimina únicamente la documentación que ya no corresponda al código.
4. En ambos casos actualiza `docs/README.md`, `docs/02-modulos/README.md`, el árbol y el mapeo de esta skill, las reglas afectadas y las referencias entre capas. Comprueba los enlaces resultantes.

## Qué excluir

No registrar reformateos, cambios puramente de redacción, listas de archivos generados ni contenido minificado. Documentar el origen y el comando de regeneración cuando cambien. Evitar secretos, credenciales, dumps privados, bloques largos de código, promesas futuras y documentación de funciones supuestas.
