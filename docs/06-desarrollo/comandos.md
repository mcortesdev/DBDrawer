# Comandos y comprobaciones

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

`.github/workflows/desktop.yml` activa **Compilar DBDrawer** únicamente al subir tags. El patrón `**` admite cualquier nombre, incluso con barras. El trabajo omite los eventos de eliminación. No hay disparador manual ni por cambios en ramas.

Cada plataforma ejecuta [release-version.mjs](../../tools/release-version.mjs) inmediatamente después del checkout. El script lee `GITHUB_REF_NAME` y toma el último segmento del tag. Acepta tres números sin ceros iniciales y un prefijo opcional `v` o `V`. Por ejemplo, `release/v1.2.3` produce `1.2.3`. Los límites de los componentes son 255, 255 y 65535 por [compatibilidad con MSI](https://learn.microsoft.com/en-us/windows/win32/msi/productversion). Un tag como `latest` o `v1.2.3-rc.1` detiene el trabajo antes de compilar.

El script ajusta `src-tauri/tauri.conf.json` y la versión de `dbdrawer` en `src-tauri/Cargo.toml` y `src-tauri/Cargo.lock` solo en la copia del runner. Mantiene las dependencias bloqueadas y no modifica la rama ni el tag.

Antes de subir el primer tag, [configura la firma de actualizaciones](#firma-de-actualizaciones). Crea el tag en el commit deseado y súbelo a GitHub. Sustituye `v0.1.0` por la versión elegida.

```sh
git tag v0.1.0
git push origin refs/tags/v0.1.0
```

El trabajo `desktop` usa permisos de lectura, checkout@v7 sin persistir credenciales, Rust estable y CLI Tauri 2.13.1 con Cargo bloqueado. Cada fila sube su artefacto con upload-artifact@v7, incluidas las firmas correspondientes. Falla si no encuentra archivos y las demás filas pueden continuar.

| Matriz | Runner | Argumentos adicionales | Artefactos bajo `src-tauri/target` |
|---|---|---|---|
| Windows-x64 | windows-latest | `--bundles nsis,msi` | `release/bundle/nsis/*.exe` y `release/bundle/msi/*.msi` |
| Linux-x64 | ubuntu-24.04 | `--bundles deb,appimage` | `release/bundle/deb/*.deb` y `release/bundle/appimage/*.AppImage` |
| macOS-universal | macos-latest | `--target universal-apple-darwin --bundles app,dmg` | `universal-apple-darwin/release/bundle/` contiene `dmg/*.dmg`, `macos/*.app.tar.gz` y su `.sig` |

En macOS, [Tauri 2.13.1](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.13.1/crates/tauri-bundler/src/bundle.rs#L232-L238) requiere incluir `app` para generar el archivo de actualización con `createUpdaterArtifacts: true`. Antes de subir los artefactos, el runner exige un único DMG, un único archivo de actualización y su firma correspondiente, todos con contenido. Si falla esta comprobación, revisa la salida de empaquetado de macOS.

El trabajo `release` espera a que termine con éxito toda la matriz. Descarga los artefactos `DBDrawer-*` de la misma ejecución con [download-artifact](https://github.com/actions/download-artifact) y comprueba que existan los cinco instaladores y el paquete de actualización de macOS, todos con contenido. Solo este trabajo solicita `contents: write`. Usa el token de GitHub Actions como `GH_TOKEN`.

El trabajo solicita las [notas automáticas de GitHub](https://docs.github.com/en/rest/releases/releases#generate-release-notes-content-for-a-release) para el tag y escribe el cuerpo en `release-notes.md` dentro del runner. El generador lo incluye en el campo `notes` de `latest.json`. [gh release create](https://cli.github.com/manual/gh_release_create) usa el mismo archivo con `--notes-file`, verifica el tag y adjunta los instaladores. Editar la descripción posteriormente en GitHub no cambia el manifiesto publicado.

Usa un tag nuevo para cada versión. Volver a ejecutar el flujo para un release ya publicado no reemplaza sus archivos.

El flujo no ejecuta pruebas de la aplicación. La firma de actualización de Tauri es independiente de Authenticode y de la notarización de Apple.

## Firma de actualizaciones

1. En [Secrets and variables → Actions](https://github.com/mcortesdev/DBDrawer/settings/secrets/actions), crea el secreto de repositorio `TAURI_SIGNING_PRIVATE_KEY` con el contenido completo de la clave privada de Tauri que corresponde a `plugins.updater.pubkey` en `src-tauri/tauri.conf.json`. No uses la ruta ni el archivo público. Solo si la clave tiene contraseña, crea `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
2. Restringe quién puede publicar tags y conserva una copia segura de la clave fuera del repositorio. No la incluyas en commits, capturas ni logs. Un cambio de clave sin transición impide que las instalaciones existentes validen los siguientes paquetes.
3. El paso de empaquetado activa `createUpdaterArtifacts` mediante `src-tauri/tauri.release.conf.json`. La compilación local normal no requiere secretos. El workflow se detiene si falta la clave privada.
4. [update-manifest.mjs](../../tools/update-manifest.mjs) crea `latest.json` con las URLs de descarga y el contenido de cada `.sig`. Comprueba el identificador de clave y la versión declarada. El [actualizador de Tauri](https://v2.tauri.app/plugin/updater/) verifica criptográficamente el paquete y exige la versión firmada al instalar.
5. Comprueba que el último release público incluya `latest.json`. Windows selecciona NSIS o MSI y Linux selecciona AppImage o DEB según el paquete instalado. El DMG sirve para instalar por primera vez. macOS Intel y Apple Silicon se actualizan con el mismo `.app.tar.gz` universal.

Para validar el recorrido completo, instala una primera versión que incluya el actualizador. Publica una segunda versión superior y abre la primera. Revisa «Más tarde», la búsqueda manual, el reinicio y el cambio de versión. Si el repositorio cambia de ubicación, revisa el endpoint de Tauri y el prefijo permitido en `src-tauri/src/updates.rs` antes de la migración.

## Reproducir las métricas

Con el MCP codebase-memory, localiza la raíz mediante `list_projects`, comprueba `index_status` y utiliza `get_graph_schema`. Si el índice falta o está desactualizado, usa `index_repository` en modo full. Para contar aristas entrantes ejecuta en `query_graph`:

```cypher
MATCH (a)-[:CALLS]->(b:Function)
RETURN b.name, b.file_path, count(a) AS calls
ORDER BY calls DESC LIMIT 10
```

Comprueba `check_index_coverage` sobre los archivos citados y confirma los enlaces dinámicos en código. Registra la fecha y el alcance si reemplazas las métricas del índice.
