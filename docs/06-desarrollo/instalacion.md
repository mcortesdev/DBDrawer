# Instalación y arranque

Para el [editor nativo](../01-arquitectura/nativa.md) en Windows se necesita Rust estable con soporte de edición 2024, las herramientas de compilación de Visual Studio para C++ y el SDK de Windows. Ejecutar `cargo run --locked --release` en la raíz. Cargo descarga las dependencias en la primera compilación. La interfaz usa OpenGL. Los pasos de Tauri corresponden a la aplicación anterior.

## Instaladores nativos

Descarga el paquete de tu sistema desde [GitHub Releases](https://github.com/mcortesdev/DBDrawer/releases) cuando esté publicado. La primera instalación nativa es manual. Las siguientes se pueden solicitar desde [Configuración](../01-arquitectura/nativa.md#actualizaciones-nativas).

| Sistema | Instalación y reinicio |
|---|---|
| Windows x64 | EXE de NSIS por usuario en `%LOCALAPPDATA%\Programs\DBDrawer Native`. Crea un acceso en Inicio. |
| Linux x64 | DEB construido en Ubuntu 24.04. Requiere una distribución compatible y `pkexec` con agente de autorización para actualizar mediante dpkg. Ejecutable en `/usr/bin/dbdrawer-native`. Para compilar se necesitan pkg-config y libssl-dev. |
| macOS Intel y Apple Silicon | PKG universal que instala `/Applications/DBDrawer.app`. La actualización usa el instalador del sistema con autorización administrativa. |

Consulta las [limitaciones de firma de plataforma](comandos.md#firma-de-actualizaciones).

## Desarrollo con Tauri

Ejecuta los comandos desde la raíz que contiene `src/`, `tools/` y `src-tauri/`. La aplicación de escritorio toma los recursos estáticos de `src/`. Los scripts de compilación del editor y PDF no son un servidor frontend.

## Escritorio

La aplicación local consulta GitHub sin credenciales. Si no hay conexión o aún no existe el manifiesto, puedes trabajar normalmente. Para probar la instalación automática usa dos [versiones publicadas y firmadas](comandos.md#firma-de-actualizaciones).

Los iconos nativos ya están en `src-tauri/icons/`. Si modificas el [logo](../../src/assets/dbdrawer.svg), [regenera los iconos](comandos.md) antes de compilar y vuelve a abrir la aplicación.

| Entorno | Preparación |
|---|---|
| Común | Rust estable compatible con edición 2024, Cargo y herramientas de compilación nativas de Tauri 2 |
| Windows | Compilador y SDK de Windows, WebView2. En PowerShell comprueba que Cargo esté en PATH. |
| Ubuntu 24.04 | El workflow instala build-essential, libwebkit2gtk-4.1-dev, libayatana-appindicator3-dev, librsvg2-dev, libssl-dev, patchelf, xdg-utils y libfuse2t64. |
| macOS | Herramientas de compilación nativas. Para el DMG universal el workflow añade los targets aarch64-apple-darwin y x86_64-apple-darwin. |

1. Verifica que `src/vendor/` contenga `editor.js`, `editor.css`, `pdf.js` y los avisos de licencias. Revisa también `src-tauri/icons/`.
2. Ejecuta `cargo run --manifest-path src-tauri/Cargo.toml --locked`. La primera compilación puede necesitar descargar dependencias.
3. En la pantalla de espacios elige **Nuevo proyecto suelto** o abre una carpeta. Usa **Ver ejemplos** y guarda una copia en una ubicación de prueba.
4. Modifica una tabla, espera la indicación de guardado y reabre el documento. Prueba una exportación con **Guardar como**.

Si Windows impide reemplazar `src-tauri/target/debug/dbdrawer.exe`, guarda el trabajo y cierra la instancia que usa ese ejecutable antes de recompilar. No borres proyectos ni el registro para solucionar un bloqueo del binario.

## Interfaz en navegador

Abre `src/index.html` en Edge para revisar la interfaz. Sin `window.__TAURI__` aparece el selector de motor. El navegador permite abrir JSON, guardar localmente y descargar archivos. Para probar espacios, diálogos nativos, conflictos en disco y apertura del último resultado usa escritorio. Los almacenes locales de ambos entornos pueden diferir.

## Regeneración opcional

Para modificar los paquetes integrados usa Node y npm. No hay script `npm start`. Con las versiones de `package-lock.json` ejecuta:

```sh
npm ci
npm run build:editor
npm run build:pdf
```

Conserva las salidas y avisos de licencia indicados en [Stack](../01-arquitectura/stack.md). El workflow de escritorio toma los archivos existentes y no ejecuta estos tres comandos.
