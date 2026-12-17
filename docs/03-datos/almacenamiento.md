# Almacenamiento y concurrencia

El [editor nativo](../01-arquitectura/nativa.md#persistencia-y-compatibilidad) mantiene preferencias independientes en `native.json` y compara el contenido previo antes de guardar un proyecto.

| Medio | Ruta o clave | Uso | ¿Público? |
|---|---|---|---|
| Configuración Tauri | `app.path().app_config_dir()/workspaces.json` | Array JSON de carpetas recientes. Identificador `com.mcortes.dbdrawer` | Local al perfil |
| Espacio | `<carpeta>/*.dbdrawer` | Proyectos directos sin recursión | Depende de permisos de la carpeta |
| Documento suelto | Ruta elegida en diálogo | Mismo JSON editable fuera del registro | Depende del sistema |
| Almacenamiento web | `dbdrawer.v1` | Último proyecto local del origen y recuperación | Local al origen |
| Preferencias | `dbdrawer.preferences.v1` | Ajustes de todos los proyectos del mismo entorno | Local al origen |
| Exportaciones | `<directorio del proyecto>/export/<nombre>.<ext>` | Destino inicial de SQL, PNG, SVG, PDF y JSON | Elegido por usuario |
| Temporales | Directorio del archivo de destino | `NamedTempFile` antes de persistir | Local |
| Recursos empaquetados | `src/vendor/` y `src/assets/engines/` | Editor, PDF, iconos y licencias | Distribuidos con la aplicación |

No se configura almacenamiento remoto. Si se elige una carpeta sincronizada, la sincronización es externa. El proyecto y sus cuerpos SQL se guardan en texto legible.

## Ciclo de lectura y escritura

1. `projects` enumera archivos ordinarios con extensión dbdrawer sin distinguir mayúsculas. `workspace_projects` exige una carpeta registrada. Un resumen ilegible puede aparecer sin motor ni contador.
2. `open_document` verifica la carpeta y la extensión para rutas suministradas o presenta un selector. Rechaza el enlace simbólico final y archivos no regulares. Registra documentos dbdrawer abiertos en `Files`.
3. `saveToDisk` encadena promesas en `pending`. Si cambia el contenido, transmite `previous` y el nuevo JSON. `save_document` solo acepta una ruta abierta o creada en esta sesión.
4. `write_file` escribe y sincroniza el temporal. Para crear usa `persist_noclobber`. Para actualizar compara el texto de disco con `previous`, rechaza el enlace final y persiste. La comprobación es optimista y no bloquea a editores externos.
5. Un error fija `writeError`. `readyToSwitch` ofrece copia antes de cambiar. `onCloseRequested` espera la cola y ante conflicto ofrece copia o salida con descarte.

## Exportación

`export_directory` intenta crear `export` junto al documento autorizado. Si no hay subcarpeta disponible usa el padre. Sin proyecto solicita Documentos cuando el sistema permite resolverlo. El selector nativo puede cambiar nombre y carpeta.

`write_export` valida la extensión. Si debe añadirla, evita sobrescribir una ruta no confirmada. Si estaba explícita delega la confirmación al diálogo. `LastExport` conserva solo el último resultado correcto. `export_target` exige esa ruta y rechaza abrir un archivo ausente o un enlace simbólico final. Para la carpeta comprueba el padre. Estas comprobaciones no equivalen a verificar cada componente de la ruta.

En navegador, `download` usa una URL de Blob y el atributo download. El navegador decide la ubicación. La notificación de apertura requiere confirmación del backend.

## Añadir un destino

1. Define selección, permisos, cancelación y política de reemplazo en `src-tauri/src/workspace.rs`.
2. Registra el comando en `lib.rs` y revisa `capabilities/default.json`. Mantén la autorización en Rust.
3. Integra el destino en `workspaces.js` o `main.js::download` y conserva la alternativa web.
4. Prueba permisos insuficientes, rutas Unicode, conflictos, cancelación y copia. Actualiza [IPC](../04-rutas-api/rutas-api.md).
