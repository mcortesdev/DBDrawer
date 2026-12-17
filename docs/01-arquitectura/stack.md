# Stack y versiones

## Recursos gráficos del editor Rust

Los archivos TTF se distribuyen en [native/assets/fonts](../../native/assets/fonts) e ingresan en el binario mediante `include_bytes!`. No se requiere instalarlos en el equipo. Conservar las licencias al distribuirlos.

| Recurso | Uso | Licencia incluida |
|---|---|---|
| [Inter 4.1](https://github.com/rsms/inter/releases/tag/v4.1) | Regular y SemiBold en controles y títulos | [SIL OFL 1.1](../../native/assets/fonts/Inter-OFL.txt) |
| [JetBrains Mono 2.304](https://github.com/JetBrains/JetBrainsMono/releases/tag/v2.304) | Código y tipos | [SIL OFL 1.1](../../native/assets/fonts/JetBrainsMono-OFL.txt) |
| [lucide-static 0.468.0](https://www.npmjs.com/package/lucide-static/v/0.468.0) | Fuente de iconos de la interfaz | [ISC y atribución de Feather](../../native/assets/fonts/Lucide-LICENSE.txt) |

El editor usa `ttf-parser` 0.25.1 (MIT o Apache-2.0) para medir los textos de las tarjetas y extraer las curvas de los iconos de Lucide en las [exportaciones del diagrama](nativa.md#lectura-del-diagrama).

## Actualizador Rust

El [actualizador nativo](nativa.md#actualizaciones-nativas) usa reqwest 0.13.5 con TLS del sistema en un hilo de trabajo, semver 1.0.28 para comparar versiones, minisign-verify 0.3.2 para autenticar el manifiesto y sha2 0.11.3 para el instalador. El firmador de publicación fija minisign 0.10.0 en su [manifiesto](../../tools/signer/Cargo.toml) y tiene su propio [Cargo.lock](../../tools/signer/Cargo.lock). Esta versión admite claves cifradas por Tauri incluso cuando la contraseña está vacía.

## Aplicación Tauri

El [editor nativo](nativa.md) usa Rust 2024, egui y eframe. Sus dependencias se fijan en el Cargo.lock raíz. Las versiones siguientes corresponden a Tauri.

`src-tauri/Cargo.toml` declara rangos, `Cargo.lock` fija las versiones que usa `--locked`. El paquete `dbdrawer` y `tauri.conf.json` indican 0.1.0 para desarrollo local. La [versión del tag](../06-desarrollo/comandos.md#integración-continua) se aplica al paquete nativo. Rust usa edición 2024. La ventana `main` arranca a 1440 × 900, con mínimo 900 × 600.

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
