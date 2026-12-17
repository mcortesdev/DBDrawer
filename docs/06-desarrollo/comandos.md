# Comandos y comprobaciones

## Editor nativo

Para comprobar la [barra integrada](../01-arquitectura/nativa.md#navegación-y-barra-flotante), ejecuta `cargo test --release --locked titlebar::`. La prueba simula clics en una ventana de 900 × 600 y comprueba los comandos que emite egui. Verifica el movimiento y los bordes en el sistema operativo de destino.

La prueba `sidebar_animation_and_mouse_navigation` simula el paso del tiempo y los eventos de rueda en egui. Comprueba los dos ejes, la interrupción del encuadre y el zoom centrado en el cursor. La prueba `sidebar_frames_direct_neighbors` verifica el centro de la vista, los límites de las tarjetas, el espacio del minimapa y las tablas aisladas. La prueba `selection_highlights_only_direct_links` verifica el resaltado de claves y conexiones directas con selección simple y múltiple, y comprueba que se conserve la geometría de exportación.

Ejecuta `cargo test --release --locked import_sql::` para comprobar los dialectos, los archivos UTF-8, las referencias y los errores. La prueba `mysql_view_and_enum_roundtrip` comprueba la lectura de DEFINER, la exclusión de tablas provisionales y la reimportación de ENUM. Las pruebas `mysql_storage_roundtrip` y `tabs_keep_files_and_history` cubren la reimportación de índices, opciones de tabla y autoincrementos, y el aislamiento de pestañas y carpetas. La prueba `phpmyadmin_dump` comprueba ROW_FORMAT, USING BTREE, UNSIGNED y destinos UNIQUE con un esquema sintético. Ejecuta `cargo test --release --locked export_unique_target` para verificar que se conservan al exportar y volver a importar. La prueba `import_exported_tables` vuelve a leer las tablas y relaciones del SQL de la tienda. Para una prueba manual pega el [ejemplo del importador](../02-modulos/08-importacion-sql/overview.md), comprueba dos tablas y una relación 1:N y cierra el diagrama para revisar el aviso de cambios pendientes.

Desde la raíz con Rust estable y las herramientas de compilación del sistema instaladas, ejecutar

```sh
cargo fmt --all --check
cargo test --release --locked
cargo build --release --locked
cargo run --release --locked
```

Las pruebas cubren el ejemplo, la conservación de campos, una relación N:M, datos inválidos, cambios externos, un diagrama de 500 tablas, resaltado SQL y exportaciones. La prueba `embedded_design_resources` comprueba caracteres españoles e iconos de Lucide en un contexto de egui. Para revisar el [sistema de diseño](../01-arquitectura/nativa.md#sistema-de-diseño), elegir **Ver ejemplo**, verificar los colores de las claves y abrir una tabla con doble clic. Guardar en una ruta nueva.

Para comprobar el selector de motores, ejecutar `cargo test --release --locked engines::`. Las pruebas rasterizan los seis SVG y simulan la selección de cada tarjeta en egui, verificando que se mantenga el nombre del proyecto.

Para probar la [barra flotante](../01-arquitectura/nativa.md#navegación-y-barra-flotante), ejecutar `cargo test --release --locked toolbar::`. Se comprueban los anchos de lienzo de 400 a 1399 puntos y se simulan clics para ocultar el panel, cambiar al modo de desplazamiento y abrir Nueva tabla sin perder la selección.

La prueba `curved_links_follow_ports_and_saved_offsets` comprueba puntos de conexión, selección de curvas, cardinalidad y desplazamientos. Para revisar el [diagrama](../01-arquitectura/nativa.md#lectura-del-diagrama), abrir **Ver ejemplo**, arrastrar una línea y comparar la posición de sus extremos antes y después. Exportar con los tres grupos y comprobar los iconos, las líneas continuas y las discontinuas.

Para revisar los [diálogos nativos](../01-arquitectura/nativa.md#diálogos-configuración-y-exportación), probar dos atajos iguales, cancelar y volver a abrir Configuración. En el ejemplo, editar una función y revisar el contador al mover el cursor. En Exportar, excluir una tabla y alternar entre SQL y PDF. La prueba `shortcuts_warn_before_saving` cubre conflictos y entradas inválidas. `preview_matches_selection` compara el texto SQL y la cantidad de páginas del PDF con la salida generada.

## Integración continua

[Compilar DBDrawer](../../.github/workflows/desktop.yml) se activa al subir un tag. Omite eliminaciones y cambios de ramas. [native-release-version.mjs](../../tools/native-release-version.mjs) acepta versiones estables como `2.0.0`, `v2.0.0` o `release/v2.0.0`, con componentes de 0 a 65535 sin ceros iniciales. Actualiza la versión del paquete dbdrawer-native en native/Cargo.toml y Cargo.lock en el runner. No crea commits.

El trabajo `desktop` ejecuta las pruebas de Rust en cada sistema y compila en release con Cargo bloqueado. Las tres filas producen un archivo cada una.

| Destino | Runner | Herramienta | Archivo |
|---|---|---|---|
| Windows x64 | windows-latest | [NSIS](../../tools/windows.nsi) | DBDrawer-windows-x64.exe |
| Linux x64 | ubuntu-24.04 | [dpkg-deb](../../tools/package-linux.sh) | DBDrawer-linux-amd64.deb |
| macOS Intel y Apple Silicon | macos-latest | [lipo y pkgbuild](../../tools/package-macos.sh) | DBDrawer-macos-universal.pkg |

En macOS, el script combina ambos ejecutables y comprueba el binario universal antes de firmar la aplicación. La ruta debe ir antes de `-verify_arch` porque `lipo` interpreta todos los argumentos siguientes como arquitecturas. Para repetir la comprobación sobre la aplicación instalada, ejecuta `lipo /Applications/DBDrawer.app/Contents/MacOS/DBDrawer -verify_arch arm64 x86_64`.

El trabajo `release` requiere que las tres filas terminen bien. Solo él solicita escritura de contenido. Reúne los artefactos de la ejecución, prueba el contrato y el firmador y prepara el [manifiesto](../../tools/native-update-manifest.mjs). El [firmador Rust](../../tools/signer/src/main.rs) comprueba su propia firma antes de generar `native-latest.json`. Se publica con los tres instaladores y las mismas notas mediante `gh release create --verify-tag`.

Para publicar notas propias, incluye `docs/releases/<versión>.md` en el commit antes de etiquetarlo. Usa la versión numérica sin prefijos, como en [2.1.0](../releases/2.1.0.md). Si el archivo falta o está vacío, GitHub genera las notas. Editar después la descripción en GitHub no cambia las notas firmadas que muestra la aplicación.

## Firma de actualizaciones

1. En [Actions](https://github.com/mcortesdev/DBDrawer/settings/secrets/actions), conservar `TAURI_SIGNING_PRIVATE_KEY` con la clave privada en base64 correspondiente a [native/update.pub](../../native/update.pub). Si tiene contraseña, configurar `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Se conserva el formato de los secretos de la versión Tauri. Se entregan solo al paso de firma. Restringir la publicación de tags y guardar la clave fuera del repositorio.
2. Ejecutar `cargo test --release --locked`, `node --test tools/release.test.mjs` y `cargo test --manifest-path tools/signer/Cargo.toml --locked --release`. Las pruebas usan datos temporales y claves de prueba con y sin contraseña. No requieren secretos ni instalan paquetes en el sistema.
3. Con los cambios en el commit que se quiere distribuir, subir un tag nuevo. El workflow no reemplaza releases existentes.
4. Comprobar los cuatro archivos publicados. Instalar manualmente la primera versión nativa y probar la actualización con una segunda versión superior. Revisar el aviso, las notas, la protección de cambios, el reinicio y la versión instalada en cada sistema. Probar también sin conexión.

La firma de Minisign protege el manifiesto y los hashes. Windows no incluye Authenticode. La aplicación macOS lleva firma local ad hoc y el paquete carece de firma Developer ID y notarización. El sistema operativo puede mostrar advertencias o impedir la instalación.
