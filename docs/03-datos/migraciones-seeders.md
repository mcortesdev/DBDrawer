# Compatibilidad y datos de ejemplo

```text
src/
  main.js          validate, replaceProject, addJunction, example
  workspaces.js    parseProject, openFile, copyProject
  groups.js        validateGroups
  programs.js      validatePrograms
  program-draw.js  preparePrograms
  types.js         columnTypes.mount
  parameters.js    parameterPanel
```

El proyecto no tiene migraciones ORM, directorio de seeders ni campo de versión del documento. La rama local carecía de commits al levantar el inventario. La secuencia siguiente describe el orden efectivo de carga, sin asignar fechas históricas.

| Paso | Entrada | Transformación o condición |
|---|---|---|
| 1 | Archivo nativo o JSON | `parseProject` deserializa, llama a `validate` y quita `preview`. En navegador el input `#open` tiene su propio flujo de validación. |
| 2 | Referencias sin `kind` | `validate` asigna `1:N`. Rechaza extremos inexistentes y parejas N:M duplicadas. |
| 3 | Proyecto sin grupos o programas | Los validadores admiten la ausencia de ambas colecciones. |
| 4 | Referencia antigua `N:M` | `replaceProject` retira la arista y llama a `addJunction`. Se generan IDs, nombre libre y dos referencias. La tabla puente queda en el documento en memoria. |
| 5 | Programa sin coordenadas | `preparePrograms` busca un sitio próximo a la primera dependencia o al primer nodo existente. |
| 6 | Edición posterior | El selector mantiene el tipo anterior y el editor admite firmas SQL manuales. Al persistir se escribe la representación actual. |

Abrir un proyecto existente no fuerza una reescritura inmediata. La conversión del proyecto activo se aplica en memoria. En escritorio, **Recuperar** usa una copia de `dbdrawer.v1` y mantiene el dato local. Importar JSON crea un documento independiente.

## Tienda de ejemplo

`example()` se ejecuta desde **Ver ejemplos**. En escritorio solicita un archivo mediante `copyProject`. En navegador entra como vista previa y el primer `commit` la convierte en proyecto local. **Continuar** crea un proyecto vacío.

| Entidad | Relaciones o efecto |
|---|---|
| `clientes` y `categorias` | Tablas padre |
| `pedidos` y `direcciones` | Ambas referencian clientes |
| `productos` | Referencia categorias |
| `detalle_pedido` | Referencia pedidos y productos |
| `sp_cambiar_ciudad` | Actualiza direcciones |
| `fn_total_pedido` | Suma cantidad por precio en detalle_pedido |
| `trg_validar_stock` | Antes de insertar o actualizar productos, rechaza stock negativo |

El ejemplo usa PostgreSQL, seis tablas, cinco referencias y tres objetos habilitados. No inserta filas en una base. Para probar compatibilidad, abre una copia con campos antiguos, guárdala y verifica al reabrir que el número de puentes no vuelva a crecer.
