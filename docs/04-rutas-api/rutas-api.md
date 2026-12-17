# API nativa de Tauri

La frontera entre WebView y Rust es `window.__TAURI__.core.invoke`. `src-tauri/src/lib.rs` registra once comandos en `tauri::generate_handler!`. Nueve corresponden a `workspace.rs` y dos a `updates.rs`. Las URI de las tablas son nombres internos de invocación.

## Actualizaciones

| Comando | Entrada | Resultado |
|---|---|---|
| `check_update` | Sin argumentos | Devuelve `{ version, notes }` para una versión superior o `null` si no hay actualización. `notes` proviene de `Update.body` y puede ser `null`. Guarda la actualización en `Available` y rechaza URLs fuera del directorio de descargas del repositorio. Tiempo límite de consulta de 12 segundos. |
| `install_update` | `version` y canal `progress` | Consume la actualización comprobada si coincide la versión. Descarga con límite de 10 minutos. Envía 100 al finalizar la descarga, antes de verificar e instalar. En Windows el instalador relanza la app. En Linux y macOS Rust solicita el reinicio. |

La interfaz no suministra la URL ni la firma. Si la instalación falla, hay que consultar de nuevo.

## Ventana principal y espacios

| Método | URI | Nombre | Control equivalente a middleware | Handler |
|---|---|---|---|---|
| invoke | `workspaces` | Listar recientes | Registro del perfil | `workspaces` |
| invoke | `pick_workspace` | Elegir o crear carpeta | Diálogo del sistema, `valid_name` | `pick_workspace` |
| invoke | `forget_workspace` | Quitar de recientes | Solo registro | `forget_workspace` |
| invoke | `workspace_projects` | Enumerar archivos | Carpeta en `recent` | `workspace_projects` |

## Documentos y salidas

| Método | URI | Nombre | Control equivalente a middleware | Handler |
|---|---|---|---|---|
| invoke | `open_document` | Abrir documento | Diálogo o padre registrado, validación de archivo | `open_document` |
| invoke | `create_document` | Crear documento | Nombre válido, carpeta reciente o diálogo, sin reemplazo | `create_document` |
| invoke | `save_document` | Actualizar documento | `Files` y coincidencia de `previous` | `save_document` |
| invoke binario | `save_export` | Guardar derivado | `parse_export`, ruta de proyecto autorizada, diálogo | `save_export` |
| invoke | `open_export` | Abrir resultado | `LastExport` y existencia del destino | `open_export` |

## Contratos observables desde JavaScript

| Comando | Entrada | Resultado correcto |
|---|---|---|
| `workspaces` | Sin argumentos | Lista de `{path,name,count}`. Conteo nulo si falla el acceso. |
| `pick_workspace` | `name` opcional. Si existe, crea una subcarpeta. | Ruta o `null` |
| `forget_workspace` | `folder` | Unidad. La carpeta permanece. |
| `workspace_projects` | `folder` | Lista ordenada por ruta con `path,name,engine,count`. Los últimos dos son opcionales. |
| `open_document` | `path` opcional | `{path,content}` o `null` |
| `create_document` | `folder` opcional, `name,content` | Ruta .dbdrawer o `null` |
| `save_document` | `path,content,previous` como cadenas | Unidad |
| `save_export` | `Uint8Array` descrito abajo | Ruta definitiva o `null` |
| `open_export` | `path` y booleano `folder` | Unidad. Con true se abre el padre. |

`save_export` recibe una primera línea UTF-8 de JSON con `project` (ruta o null), `name` y `ext`, un byte LF y los bytes originales. `parse_export` divide solo una vez, exige contenido, nombre válido y extensión sql, png, svg, pdf o json. El resultado se registra después de escribir correctamente.

`Result<T,String>` rechaza la promesa con el error. La cancelación de diálogos nativos opcionales se devuelve como `null`. `download` la convierte en `false` para conservar la selección. No todos los formularios de creación usan la misma política de cancelación.

La capacidad `src-tauri/capabilities/default.json` habilita `core:default`, `core:window:allow-destroy` y `opener:default` para `main`. El backend añade controles de ruta. `Files` conserva varias rutas durante la sesión, mientras que `LastExport` conserva una. La aplicación web sin Tauri no dispone de estos comandos.
