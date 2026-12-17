# Módulo 07 — Preferencias y atajos

## Descripción

Ajustes por dispositivo, asignación de teclas y actualizaciones de escritorio.

## Acceso

Ajustes en la barra lateral o Ctrl + coma. Preferencias locales compartidas entre proyectos del mismo entorno. Usuario local, sin middleware HTTP. Consulta el [mapa de acciones](../../04-rutas-api/rutas-web.md).

### 7.1 Generales

- **Ruta** `settings / generalTab` → diálogo
- **Handler** `settings, savePreferences, applyPreferences`
- **Modelo** `prefs`
- **Descripción** Motor inicial vacío usa el actual. Velocidad 0.5, 1 o 2. Rejilla, minimapa y tipos empiezan activos. La alineación a 17 unidades empieza desactivada.

### 7.2 Combinaciones

- **Ruta** `keysTab / resetPrefs` → atajos
- **Handler** `shortcutEditor, readKeys, keyCombo, shortcutConflicts`
- **Modelo** `prefs.keys`
- **Descripción** El editor captura combinaciones. Retroceso o Supr quitan una. Los conflictos impiden guardar. Las personalizaciones existentes tienen preferencia al incorporar valores predeterminados.

### 7.3 Ejecución

- **Ruta** `keydown` → documento
- **Handler** `document.onkeydown, updateKeyHints`
- **Modelo** `defaultKeys, fixedKeys`
- **Descripción** Se ignoran campos editables, diálogos y arrastres tras tratar Escape. Se delega en botones salvo la acción directa de imagen y la búsqueda reservada.

### 7.4 Actualizaciones

- **Ruta** Configuración → Actualizaciones → Buscar actualizaciones. Solo en escritorio.
- **Handler** `bindUpdateSettings`, `searchUpdates`, `renderUpdates` e `installVersion` en `src/updates.js`.
- **Modelo** Versión instalada, consulta en curso y último resultado con notas en memoria, compartidos con [Espacios de trabajo](../01-espacios-proyectos/overview.md#14-actualizaciones-de-escritorio). El panel muestra las notas desplegadas por defecto, antes de pulsar «Actualizar».
- **Descripción** La consulta muestra el resultado en el panel. Buscar o posponer conserva el formulario sin guardar. «Guardar e instalar» espera las escrituras, valida los atajos y guarda las preferencias antes de [instalar](../../04-rutas-api/rutas-api.md#actualizaciones). Si falla la validación o el guardado, se puede corregir sin cerrar Configuración.

### 7.5 Actualizaciones nativas

- **Ruta** Inicio → Ver actualización o Configuración → Actualizaciones.
- **Handler** `Drawer::open_updates` y `Updates::show` presentan la versión y las notas. El diálogo guarda las preferencias antes de llamar a `start_install`.
- **Modelo** `Updates` conserva en memoria el estado de consulta, los datos de la versión y el progreso.
- **Descripción** [El actualizador Rust](../../01-arquitectura/nativa.md#actualizaciones-nativas) comprueba el manifiesto y la descarga antes de instalar.

## Cómo extender

1. Registra el valor inicial, lectura, control y aplicación de cada ajuste en `main.js`.
2. Añade cada acción a `defaultKeys` y al despachador. Si carece de botón, define etiqueta, icono y ejecución como `image`.
3. Prueba conflictos con Ctrl + F y Escape, reinicio, perfil anterior y edición dentro de Monaco.
4. Al añadir una plataforma, sincroniza `package`, el instalador, la matriz de Actions, el generador de manifiesto y las pruebas de distribución.

## Archivos clave

```text
src/shortcuts.js
src/updates.js
src/main.js
src/index.html
src/styles.css
native/src/settings.rs
native/src/updates.rs
```
