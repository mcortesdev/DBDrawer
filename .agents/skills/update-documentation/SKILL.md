---
name: update-documentation
description: Sincroniza las guías de DBDrawer con el editor Rust, los recursos, el modelo, los exportadores, las pruebas y la publicación.
---

# Mantener la documentación de DBDrawer

La tarea no termina si `docs/` no refleja el código. Documenta el comportamiento observable en el mismo cambio. El código, la configuración y los contratos verificados tienen prioridad sobre el README y las capturas.

## Contratos compartidos

- Clasifica los cambios por función y consumidor. Consulta el mapa de archivos y la guía nativa.
- Al modificar motores, contrasta catálogo, editor, validación, ejemplo y SQL generado.
- Al modificar geometría, revisa lienzo, vista previa, SVG, PNG y PDF.
- Sigue los eventos desde Drawer y Panel hasta el modelo, el sistema de archivos o el actualizador. Comprueba errores y cancelación.
- Enlaza el documento que define cada contrato para evitar explicaciones duplicadas. En el cierre indica qué guías cambiaste o por qué siguen vigentes.

## Estructura

```text
docs/
  README.md
  01-arquitectura/
    overview.md
    nativa.md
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
    08-importacion-sql/overview.md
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
- [ ] Localiza las funciones afectadas y sus consumidores. Para exploración estructural usa codebase-memory y contrasta en fuente los huecos, acciones, callbacks y canales.
- [ ] Determina qué cambia en el editor y los instaladores, incluidas cancelación, errores y compatibilidad.
- [ ] Actualiza el módulo y las capas transversales según las tablas siguientes. Conserva las rutas relativas.
- [ ] Actualiza diagramas, tablas, capturas vigentes y pasos de reproducción afectados. No presentes una prueba simulada como integración nativa.
- [ ] Revisa [índice técnico](../../../docs/README.md), [módulos](../../../docs/02-modulos/README.md) y [guía de uso](../../../README.md).
- [ ] Comprueba enlaces y archivos ignorados con `git check-ignore`. Ejecuta las pruebas relevantes de [comandos](../../../docs/06-desarrollo/comandos.md).
- [ ] Resume qué se verificó y qué no. Si un dato necesario es incierto indica «por confirmar en `ruta`».

## Archivo de código → documento

Las rutas de destino parten de `docs/`. M01 a M08 representan `02-modulos/NN-slug/overview.md` según el árbol.

| Origen | Destino y alcance |
|---|---|
| `native/src/main.rs`, `edit.rs`, `navigation.rs`, `titlebar.rs` | `01-arquitectura/nativa.md`, `04-rutas-api/rutas-web.md` y módulos afectados por cada acción |
| `import_sql.rs` | M08, M02, M05, `03-datos/modelos.md` y pruebas de lectura del SQL exportado |
| `welcome.rs`, `storage.rs` | M01, M07, `03-datos/almacenamiento.md`, `04-rutas-api/rutas-api.md` |
| `model.rs`, `engines.rs`, `native/tienda_online.dbdrawer` | M01 a M05 según el cambio, `03-datos/modelos.md` y `03-datos/migraciones-seeders.md` |
| `diagram.rs`, `canvas.rs`, `toolbar.rs` | M02, M03, M04, M06 y geometría en la guía nativa |
| `sql_editor.rs` | M04 y M05 |
| `export.rs` | M05, M06, `05-servicios/overview.md` y destinos de archivo |
| `settings.rs`, `updates.rs`, `native/update.pub` | M07, `05-servicios/overview.md` y firma en `06-desarrollo/comandos.md` |
| `design.rs`, `icons.rs`, `native/assets/`, `native/build.rs` | `01-arquitectura/nativa.md`, `01-arquitectura/stack.md` y empaquetado si cambia un icono |
| Pruebas, Cargo, `tools/`, `.github/workflows/desktop.yml` | `06-desarrollo/comandos.md`, `06-desarrollo/instalacion.md` y `01-arquitectura/stack.md` |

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

- **Ruta** nombre de acción → evento y control o acción del sistema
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
