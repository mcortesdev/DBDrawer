# Modelo del proyecto

Los nombres en mayúscula de esta guía identifican formas de datos. En JavaScript son objetos planos, no clases ORM. DBDrawer no mantiene tablas SQL internas.

| Modelo | Tabla o ubicación lógica | Campos y función | Persistencia |
|---|---|---|---|
| Proyecto | raíz `db` | `name, engine, tables, refs` y opcionales `groups, programs` | Archivo o almacenamiento local |
| Table | `tables[]` | `id, name, color, x, y, cols` y marca opcional `junction` | Proyecto |
| Column | `tables[].cols[]` | `id, name, type, pk, required` | Proyecto |
| Ref | `refs[]` | `id, from, to, kind, offset?` | Proyecto |
| Group | `groups[]` | `id, name, color, members` | Proyecto |
| Program | `programs[]` | `id, kind, name, description, enabled, code` y par opcional `x,y` | Proyecto |
| Trigger | Program de clase `trigger` | `tableId, timing, events[]` | Proyecto |
| Procedimiento | Program de clase `procedure` | `parameters` en texto | Proyecto |
| Función | Program de clase `function` | `parameters, returns` | Proyecto |
| Dependencia | `programNodes[].cols` | Tabla, operaciones, puertos y etiqueta | Derivada al renderizar |
| Preferencias | `prefs` | `engine, speed, grid, snap, map, types, keys` | localStorage |
| Espacio | `Space` de Rust | `path, name, count` opcional | Solo rutas en el registro |
| Resumen | `Project` de Rust | `path, name, engine?, count?` | Derivado al enumerar archivos |
| Documento | `Document` y `currentFile` | `path, content` para comparar antes de escribir | Memoria de sesión |
| Estado de acceso | `Files` y `LastExport` | Conjunto de documentos abiertos y ruta de la última exportación | Memoria de Rust |
| Historial y vista | `past, future, selected, drag, zoom, mode, showPrograms` | Navegación e interacción | Memoria de la ventana |

## Relaciones

```mermaid
erDiagram
  PROYECTO ||--o{ TABLA : contiene
  TABLA ||--|{ COLUMNA : define
  COLUMNA ||--o| REFERENCIA : origen
  COLUMNA ||--o{ REFERENCIA : destino
  PROYECTO ||--o{ GRUPO : organiza
  GRUPO o|--|{ TABLA : agrupa
  PROYECTO ||--o{ PROGRAMA : incluye
  PROGRAMA ||--o| TRIGGER : especializa
  TABLA ||--o{ TRIGGER : activa
  PROGRAMA ||--o{ DEPENDENCIA : deduce
  TABLA ||--o{ DEPENDENCIA : participa
  TABLA {
    string id PK
    string name
    boolean junction
  }
  COLUMNA {
    string id PK
    string type
    boolean pk
    boolean required
  }
  REFERENCIA {
    string id PK
    string from FK
    string to FK
    string kind
  }
```

El diagrama representa el documento tras la conversión de N:M. `from` y `to` apuntan a columnas. La pertenencia a tabla viene del anidamiento. Las dependencias calculadas no son claves foráneas.

## Invariantes y lecturas

| Función | Contrato observado |
|---|---|
| `uid` y `validate.register` en `src/main.js` | Se genera UUID. Se aceptan exactamente 36 caracteres hexadecimales minúsculos o guiones, únicos entre entidades. La expresión no comprueba todas las reglas UUID. |
| `validate` | Nombre con letra ASCII o guion bajo inicial y caracteres de palabra. Tablas únicas por proyecto y columnas por tabla sin distinguir mayúsculas. Al menos una columna, coordenadas finitas y color hexadecimal de seis dígitos. |
| `validType` y `columnTypes.mount` | Tipo simple con cero, uno o dos argumentos enteros. El selector conserva valores heredados. El catálogo no es una validación SQL completa. |
| `table, field, owner` | Resuelven tabla por ID, columna por ID y tabla propietaria de columna. |
| `simpleKey, keyType, sameType` | Una única columna PK. Se normalizan smallserial, serial y bigserial a smallint, integer y bigint antes de comparar sin distinción de caja. |
| `relationError` y `validate` | El formulario impide origen PK simple en 1:N. La importación valida unicidad del origen, tipo y destino pero no repite esa comprobación específica. |
| `edgeGeometry` | `offset` acepta números finitos en `first, last, center, left, right`. Son desplazamientos, no coordenadas absolutas. |
| `validateGroups` | Nombre no vacío de hasta 64 caracteres, miembros existentes y exclusivos, al menos uno. |
| `validatePrograms` | Nombre de hasta 64 caracteres único por clase. Tabla, momentos y eventos válidos para triggers. Código y descripción de tipo cadena. |
| `projectJSON` | Excluye `preview`. La serialización no introduce una versión de esquema. |

[Compatibilidad](migraciones-seeders.md) · [Ubicaciones físicas](almacenamiento.md)
