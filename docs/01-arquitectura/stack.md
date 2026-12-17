# Stack y versiones

`src-tauri/Cargo.toml` declara rangos, `Cargo.lock` fija las versiones que usa `--locked`. El paquete `dbdrawer` y `tauri.conf.json` indican 0.1.0 para desarrollo local. En GitHub Actions, [la versión del tag](../06-desarrollo/comandos.md#integración-continua) sustituye ese valor para cada plataforma. Rust usa edición 2024. La ventana `main` arranca a 1440 × 900, con mínimo 900 × 600.

| Paquete | Versión resuelta | Uso |
|---|---|---|
| tauri | 2.13.1 | Ventana, estado, IPC, directorios |
| tauri-build | 2.8.1 | `build.rs` ejecuta `tauri_build::build` y pide a Cargo repetir el proceso al cambiar `icons/icon.ico` para actualizar el recurso de Windows |
| tauri-plugin-opener | 2.7.3 | `open_export` abre archivo o directorio |
| tauri-plugin-updater | 2.14.1 | Consulta GitHub Releases, compara versiones y verifica el paquete firmado antes de instalarlo |
| rfd | 0.15.4 | Diálogos asíncronos de carpetas, apertura y guardado |
| tempfile | 3.27.0 | `NamedTempFile` y pruebas con directorios aislados |
| serde | 1.0.230 | Contratos Rust de entrada y salida |
| serde_json | 1.0.157 | Registro, resumen de proyectos y cabecera de exportación |

## Recursos de interfaz

HTML, CSS, SVG, Canvas y JavaScript del WebView. `frontendDist` apunta a `../src`, `withGlobalTauri` habilita `window.__TAURI__` y `app.security.csp` vale `null`. No hay servidor frontend de desarrollo configurado. Los paquetes siguientes son dependencias de desarrollo de `package.json` y `package-lock.json`.

| Paquete | Versión | Uso |
|---|---|---|
| esbuild | 0.25.12 | Genera los paquetes locales de editor y PDF |
| monaco-editor | 0.52.2 | Edición, sugerencias y resaltado SQL |
| sql-formatter | 15.6.10 | Formato del bloque o selección por dialecto |
| pdfkit | 0.17.2 | Páginas, fuentes, recorte y escritura PDF |
| svg-to-pdfkit | 0.1.8 | Dibuja la escena SVG en las páginas |
| @fontsource/inter | 5.2.8 | Fuentes latinas 400 y 600 incrustadas |

## Arranque y entorno

| Nombre | Ámbito | Efecto |
|---|---|---|
| `RUSTUP_TOOLCHAIN=stable` | Workflow desktop | Selección de toolchain al empaquetar |
| `TAURI_SIGNING_PRIVATE_KEY` y contraseña opcional `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Paso de empaquetado en Actions | Firma de actualizaciones. Consulta la [configuración](../06-desarrollo/comandos.md#firma-de-actualizaciones). |
| `matrix.platform`, `matrix.runner`, `matrix.args`, `matrix.files` | Contexto de Actions | Seleccionan SO, opciones y artefactos |
| `window.__TAURI__` | WebView, no variable del sistema | Determina el uso de IPC frente al modo navegador |

El arranque no requiere credenciales ni configuración de conexión. `tools/build-editor.mjs` y `tools/build-pdf.mjs` son los scripts de generación. Los avisos de terceros están en `src/vendor/` y `src/assets/engines/LICENSE`. Consulta [instalación](../06-desarrollo/instalacion.md).
