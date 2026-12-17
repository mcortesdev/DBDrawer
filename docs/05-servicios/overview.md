# Servicios e integraciones

| Servicio | Entrada y salida |
|---|---|
| [Análisis SQL](../02-modulos/08-importacion-sql/overview.md) | Convierte definiciones de tablas en un borrador de proyecto local y presenta avisos de compatibilidad. |
| [Archivos locales](../03-datos/almacenamiento.md) | Documento JSON, preferencias e historial de edición. El historial solo vive durante la sesión. |
| [Generación SQL](../02-modulos/05-exportacion-sql/overview.md) | El motor y la selección determinan el texto. El editor no abre conexiones a servidores de bases de datos. |
| [Exportación visual](../02-modulos/06-exportacion-visual/overview.md) | La escena filtrada produce SVG, PNG o PDF con los recursos locales. |
| [Actualizaciones](../01-arquitectura/nativa.md#actualizaciones-nativas) | El editor consulta el manifiesto de GitHub Releases y verifica la firma con [la clave pública](../../native/update.pub). La instalación requiere una acción del usuario. |
| [Publicación](../06-desarrollo/comandos.md#integración-continua) | GitHub Actions compila por tag, calcula tamaños y hashes con Node.js y firma el manifiesto con el [firmador Rust](../../tools/signer/src/main.rs). |

Mantén sincronizados los nombres de los instaladores en el workflow, el [generador del manifiesto](../../tools/native-update-manifest.mjs), el cliente y las [pruebas de publicación](../../tools/release.test.mjs).
