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

## Aplicación

La [importación SQL](../02-modulos/08-importacion-sql/overview.md) usa sqlparser 0.53.0 con la característica std para tokenizar el texto y analizar las definiciones por dialecto.

Los instaladores incluyen la licencia de los logos de los motores como `Engines-LICENSE.txt` junto a los avisos de las fuentes.

[Cargo.toml](../../native/Cargo.toml) declara las dependencias y [Cargo.lock](../../Cargo.lock) fija la resolución del workspace. eframe y egui crean la ventana y los controles. Serde lee y escribe JSON, rfd abre los selectores de archivos y tempfile prepara escrituras y descargas. resvg procesa los SVG, svg2pdf y pdf-writer producen PDF.

Los [logos de los motores](../../native/assets/engines) incluyen su [licencia](../../native/assets/engines/LICENSE). El [directorio de iconos](../../native/assets/icons) conserva el diseño SVG y las versiones PNG, ICO e ICNS de la aplicación. El PNG de 128 píxeles sirve para la ventana y Linux. Windows usa el ICO en el ejecutable y el instalador. La aplicación de macOS usa el ICNS.
