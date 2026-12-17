# Mapa de acciones de interfaz

En la [interfaz nativa](../01-arquitectura/nativa.md) los eventos se procesan en Drawer y Panel. El mapa web se aplica a la edición Tauri.

En Rust, el inicio y **Buscar actualizaciones** invocan `Updates::search`. **Instalar y reiniciar** pasa por la validación del diálogo de preferencias. Véase el [flujo nativo](../01-arquitectura/nativa.md#actualizaciones-nativas).

No hay servidor web de aplicación ni router HTTP. La columna URI identifica selectores DOM. El nombre es el valor de `data-action`, el ID o el evento que se enlaza directamente. En `src/main.js` el clic delegado obtiene el `data-id` más cercano y pasa ese identificador y el botón a `actions[action]`. `programActions` se incorpora a ese registro. La columna control indica el equivalente local a middleware.

## Inicio y proyectos

| Método | URI | Nombre | Control | Handler |
|---|---|---|---|---|
| clic / Enter / espacio | `.brand` | marca | Tauri | `showSpaces(activeFolder)` |
| inicio / clic | `#checkUpdate` | Buscar actualizaciones | Tauri | `initUpdates → searchUpdates` |
| desplegar | `#homeNotes / #settingsNotes` | Notas de la versión | Actualización disponible | `renderUpdates → releaseNotes` y control HTML `details` |
| clic | `#applyUpdate / #laterUpdate` | Actualizar / Más tarde | Versión disponible | `modal → installVersion` o cierre del aviso |
| clic | `#spaceOpen` | spaceOpen | raíz / carpeta | `chooseSpace / openFile` |
| clic | `#spaceNew` | spaceNew | raíz / carpeta | `chooseSpace(name) / newProject` |
| clic | `.space-row` | entrada / quitar | registro | `spaceRow → showSpaces, openFile, forget_workspace` |
| clic | `#spaceQuick / #spaceLoose` | creación / apertura suelta | Tauri | `newProject(null) / openFile` |
| clic | `#spaceBack / #spaceReturn` | volver | según contexto | `showSpaces / showEditor` |
| clic | `#spaceRecover` | recuperar | dato local válido | `copyProject` |
| clic | `aside` | new / open / save | cola pendiente | `newProject / openFile / saveCurrent` |
| clic | `#project` | rename | proyecto abierto | `modal → commit` |
| clic | `dialog` | jsonCopy / copyFile | escritorio | `download / copyProject` |
| clic | `dialog` | demo / resume | selector y copia previa | `example / replaceProject` |
| change | `#open` | abrir JSON | navegador | `validate → replaceProject` |
| cierre | ventana | discardExit | error pendiente | `onCloseRequested → destroy` |

## Esquema y navegación

| Método | URI | Nombre | Control | Handler |
|---|---|---|---|---|
| clic | `aside` | tables / refs / programs | proyecto | `switchMode` |
| input | `#filter` | filtro | modo activo | `list` |
| clic | `#list` | expand / toggleGroup | fila o sección | `list / groupState` |
| clic | `#cards / #list` | more / focus | tabla | `popup / actions.focus` |
| clic | `#heading / #zoom / #menu` | add / edit / delete | nombre, claves | `editTable / removeTable` |
| clic | `#heading / #zoom / #edges` | link / editRef / deleteRef | columnas válidas | `relation / relationError / commit` |
| clic | `#zoom / #groups / dialog` | group / editGroup / ungroup | pertenencia | `editGroup / commit` |
| clic | `#zoom` | panel / pointer / hand | editor activo | `fit / render` |
| clic | `#zoom` | arrange / fit | mínimo dos nodos para organizar | `arrange / fit` |
| clic | `#zoom` | plus / minus / reset | escala | `scale` |
| clic | `#zoom` | undo / redo | historial | `restore` |
| rueda / clic | `#canvas / #map` | zoom / recentrar | sin arrastre para rueda | `scale / view` |
| puntero | `#canvas` | seleccionar / mover | modo, botón y modificadores | `selectArea / moveEdge / draw / cancelDrag` |
| arrastre | `.port` | conectar | compatibilidad | `beginLink → previewLink → finishLink` |
| doble clic | `article / .group-frame / .routine` | editar | fuera de controles | `editTable / editGroup / editProgram` |

## Programación, exportación y ajustes

| Método | URI | Nombre | Control | Handler |
|---|---|---|---|---|
| clic | `#heading / #menu` | programPicker / create_trigger / create_procedure / create_function | `availableKinds` | `popup / editProgram` |
| clic | `#list / .routine` | newProgram / editProgram / duplicateProgram | clase e ID | `editProgram` |
| clic | `#list / #menu` | programMenu / focusProgram / removeProgram | ID | `popup / view / commit` |
| clic | `footer` | togglePrograms | existen objetos | `render → fit` |
| clic | `#parameterMode / #addParam` | cambiar modo / añadir / removeParam | firma compatible | `parameterPanel` |
| change / clic | `#templates / #suggestCode / #formatCode` | plantilla / sugerir / formato | Monaco | `mountSQL` |
| clic | `aside` | sql | abre Exportar | `openExport('sql')` |
| tecla | documento | image | atajo directo | `openExport('image')` |
| clic | `[data-format]` | sql / image / pdf | diálogo activo | `switchExport` |
| change | `.export-options / .image-export` | selección y opciones | objetos elegibles | `refresh → selectedSQL / diagramScene / pdfLayout` |
| submit | `dialog form` | confirmar exportación | selección no vacía | `download → save_export` |
| clic | `#exportNotice` | abrir archivo / carpeta / cerrar | última exportación | `notifyExport → open_export` |
| clic | `aside` | settings / Ayuda | local | `settings / modal` |
| clic | `dialog` | generalTab / keysTab / resetPrefs | configuración | `shortcutEditor / fill` |
| clic | `#updatesTab / #settingsCheck` | Actualizaciones / Buscar actualizaciones | Tauri | `showTab / searchUpdates` |
| clic | `#settingsApply / #settingsLater / #settingsInstall` | Actualizar / Más tarde / Guardar e instalar | Versión disponible y ajustes válidos al instalar | `bindUpdateSettings → installVersion` |
| submit / clic | `dialog` | aceptar / cancel | validación del formulario | `modal / dialog.close` |

Los nombres de teclas están en `src/shortcuts.js`. `Ctrl + F` y Escape son fijos. El despacho general se suspende en diálogos y campos editables. [Atajos y valores predeterminados](../06-desarrollo/comandos.md).
