# Comandos y comprobaciones

## Editor nativo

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

## Versión Tauri

## Desarrollo local

| Comando desde la raíz | Efecto |
|---|---|
| `cargo check --manifest-path src-tauri/Cargo.toml --locked` | Comprueba el crate y sus dependencias |
| `cargo run --manifest-path src-tauri/Cargo.toml --locked` | Compila y arranca la ventana |
| `cargo build --manifest-path src-tauri/Cargo.toml --locked` | Compila el binario de desarrollo, sin generar instaladores |
| `cargo test --manifest-path src-tauri/Cargo.toml --locked --lib` | Prueba proyectos, destinos, bytes de exportación y acceso al último archivo |
| `node --check src/main.js` | Valida sintaxis de un script. Repetir para los archivos tocados. |
| `node tools/program-export.test.mjs` | Contratos de generación, selección parcial y ejecución SQLite en memoria con Node 24 |
| `node tools/pdf-layout.test.mjs` | Dimensiones, orientación, cortes, cobertura del mosaico y hoja libre |
| `node tools/release-version.test.mjs` | Comprueba tags válidos e inválidos y la conservación de las dependencias en copias temporales |
| `node tools/updates.test.mjs` | Prueba el manifiesto y la interfaz con firmas y mensajes IPC simulados. No instala paquetes. |
| `npm ci` | Instala las dependencias fijadas para regenerar recursos |
| `npm run build:editor` | `tools/build-editor.mjs` genera el editor y worker locales |
| `npm run build:pdf` | `tools/build-pdf.mjs` empaqueta PDFKit, conversor y fuentes |
| `npx --yes --package=@tauri-apps/cli@2 tauri icon src/assets/dbdrawer.svg --output src-tauri/icons` | Regenera los iconos de escritorio antes de recompilar. Conserva los PNG, ICO e ICNS de la raíz de salida. Las carpetas móviles generadas no se usan. |
| `npx --yes --package=@tauri-apps/cli@2 tauri build -- --locked` | Empaqueta con Tauri CLI 2 para la plataforma actual |

Con las dependencias en caché se puede añadir `--offline` a Cargo. Las suites de Node y Rust no automatizan la ventana del sistema operativo.

## Prueba manual mínima

| Cambio | Escenario | Resultado esperado |
|---|---|---|
| Proyecto | Editar una copia desde otra aplicación y guardar desde DBDrawer | Aviso de conflicto y opción de copia |
| Esquema | Crear N:M, deshacer y rehacer | Tabla puente con dos referencias, restaurable |
| Lienzo | Mover grupo y tramo, cerrar y abrir | Posiciones y ajustes conservados |
| Programación | Crear trigger y función con parámetros | Tarjetas, dependencias y sugerencias coherentes |
| SQL | Exportar tabla hija sin su padre | Aviso y ausencia de FK huérfana |
| Gráficos | Quitar una tabla y alternar Imagen y PDF | Selección compartida, encuadre y enlaces filtrados |
| Disco | Cancelar, volver a guardar y abrir la carpeta | Se conserva la selección y se usa la ruta elegida |
| Ajustes | Asignar el mismo atajo a dos acciones | Advertencia y guardado bloqueado |

## Atajos iniciales

| Acción | Teclas en el mismo orden |
|---|---|
| Nuevo, abrir, guardar | Ctrl + N, Ctrl + O, Ctrl + S |
| Tablas, relaciones, programación | 1, 2, 3 |
| SQL, imagen | Ctrl + Shift + E, Ctrl + Shift + X |
| Ajustes, ayuda | Ctrl + coma, F1 |
| Panel, seleccionar, mano | B, V, H |
| Tabla, relación, grupo, organizar | T, R, Ctrl + G, A |
| Alejar, restaurar, acercar, ajustar | −, 0, +, F |
| Deshacer, rehacer | Ctrl + Z, Ctrl + Y |
| Buscar y cancelar, reservados | Ctrl + F, Escape |

PDF se abre desde su pestaña. `src/shortcuts.js` es la referencia de los valores iniciales. Los comandos propios de Monaco están en [Programación](../02-modulos/04-programacion/overview.md).

## Integración continua

[Compilar DBDrawer](../../.github/workflows/desktop.yml) se activa al subir un tag. Omite eliminaciones y cambios de ramas. [native-release-version.mjs](../../tools/native-release-version.mjs) acepta versiones estables como `2.0.0`, `v2.0.0` o `release/v2.0.0`, con componentes de 0 a 65535 sin ceros iniciales. Actualiza la versión del paquete dbdrawer-native en native/Cargo.toml y Cargo.lock en el runner. No crea commits.

El trabajo `desktop` ejecuta las pruebas de Rust en cada sistema y compila en release con Cargo bloqueado. Las tres filas producen un archivo cada una.

| Destino | Runner | Herramienta | Archivo |
|---|---|---|---|
| Windows x64 | windows-latest | [NSIS](../../tools/windows.nsi) | DBDrawer-windows-x64.exe |
| Linux x64 | ubuntu-24.04 | [dpkg-deb](../../tools/package-linux.sh) | DBDrawer-linux-amd64.deb |
| macOS Intel y Apple Silicon | macos-latest | [lipo y pkgbuild](../../tools/package-macos.sh) | DBDrawer-macos-universal.pkg |

En macOS, el script combina ambos ejecutables y comprueba el binario universal antes de firmar la aplicación. La ruta debe ir antes de `-verify_arch` porque `lipo` interpreta todos los argumentos siguientes como arquitecturas. Para repetir la comprobación sobre la aplicación instalada, ejecuta `lipo /Applications/DBDrawer.app/Contents/MacOS/DBDrawer -verify_arch arm64 x86_64`.

El trabajo `release` requiere que las tres filas terminen bien. Solo él solicita escritura de contenido. Reúne los artefactos de la ejecución, prueba el contrato y el firmador, genera las notas con GitHub y prepara el [manifiesto](../../tools/native-update-manifest.mjs). El [firmador Rust](../../tools/signer/src/main.rs) comprueba su propia firma antes de generar `native-latest.json`. Se publica con los tres instaladores y las mismas notas mediante `gh release create --verify-tag`. Editar después la descripción en GitHub no cambia las notas firmadas.

## Firma de actualizaciones

1. En [Actions](https://github.com/mcortesdev/DBDrawer/settings/secrets/actions), conservar `TAURI_SIGNING_PRIVATE_KEY` con la clave privada en base64 correspondiente a [native/update.pub](../../native/update.pub). Si tiene contraseña, configurar `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Se conserva el formato de los secretos de la versión Tauri. Se entregan solo al paso de firma. Restringir la publicación de tags y guardar la clave fuera del repositorio.
2. Ejecutar `cargo test --release --locked`, `node --test tools/release.test.mjs` y `cargo test --manifest-path tools/signer/Cargo.toml --locked --release`. Las pruebas usan datos temporales y una clave de prueba. No requieren secretos ni instalan paquetes en el sistema.
3. Con los cambios en el commit que se quiere distribuir, subir un tag nuevo. Por ejemplo, para la primera estable nativa se puede usar `git tag v2.0.0` seguido de `git push origin refs/tags/v2.0.0`. El workflow no reemplaza releases existentes.
4. Comprobar los cuatro archivos publicados. Instalar manualmente la primera versión nativa y probar la actualización con una segunda versión superior. Revisar el aviso, las notas, la protección de cambios, el reinicio y la versión instalada en cada sistema. Probar también sin conexión.

La firma de Minisign protege el manifiesto y los hashes. Windows no incluye Authenticode. La aplicación macOS lleva firma local ad hoc y el paquete carece de firma Developer ID y notarización. El sistema operativo puede mostrar advertencias o impedir la instalación. Los scripts anteriores de Tauri se conservan para sus pruebas y no generan los releases nativos.

## Reproducir las métricas

Con el MCP codebase-memory, localiza la raíz mediante `list_projects`, comprueba `index_status` y utiliza `get_graph_schema`. Si el índice falta o está desactualizado, usa `index_repository` en modo full. Para contar aristas entrantes ejecuta en `query_graph`:

```cypher
MATCH (a)-[:CALLS]->(b:Function)
RETURN b.name, b.file_path, count(a) AS calls
ORDER BY calls DESC LIMIT 10
```

Comprueba `check_index_coverage` sobre los archivos citados y confirma los enlaces dinámicos en código. Registra la fecha y el alcance si reemplazas las métricas del índice.
