# Capas y secuencias

| Nivel | Entrada o contrato | Responsabilidad |
|---|---|---|
| Entrada nativa | `main.rs → dbdrawer_lib::run` | Configura estados `Files`, `LastExport` y `Available`, comandos y plugins de apertura y actualización |
| Entrada visual | `index.html → main.js` | Inicializa preferencias, render y encuadre. Con `invoke` llama a `initWorkspaces`, sin él a `newProject` |
| Aplicación | `actions`, `programActions`, `modal` | Delega clics, abre formularios y espera operaciones |
| Dominio | `validate`, `relationError`, `validateGroups`, `validatePrograms` | Controla límites del documento y de la edición |
| Representación | `render`, `draw`, `view` | Pasa de datos a tarjetas, líneas SVG y transformación de cámara |
| Infraestructura | `workspaces.js` y `workspace.rs` | Cola de escrituras, selección de archivos y registro de carpetas |
| Actualizaciones | `initWorkspaces → initUpdates → check_update` | Consulta en paralelo al inicio. Solo `install_update` descarga e instala tras confirmar la versión |

## Guardar una edición

```mermaid
sequenceDiagram
  actor U as Persona
  participant M as main.js
  participant W as workspaces.js
  participant R as workspace.rs
  U->>M: Guardar tabla
  M->>M: commit, render, save
  alt Proyecto con archivo
    M->>W: saveToDisk
    W->>W: Serializar y encadenar en pending
    W->>R: save_document(path, content, previous)
    alt Contenido anterior coincide
      R-->>W: Escritura temporal y sustitución
      W->>W: Actualizar file.content
    else Archivo cambiado o error
      R-->>W: Mensaje
      W->>W: Registrar writeError y ofrecer copia
    end
  else Sin archivo y fuera de vista previa
    M->>M: localStorage.setItem
  end
```

`commit` guarda una instantánea previa, limita el historial a 80 entradas, vacía rehacer y retira `preview`. `restore` intercambia instantáneas, guarda, renderiza y encuadra. El historial está en memoria. `replaceProject` reinicia historial y selección.

## Exportar en escritorio

```mermaid
sequenceDiagram
  actor U as Persona
  participant E as openExport
  participant M as download
  participant R as workspace.rs
  U->>E: Elegir pestaña y objetos
  E->>E: selectedSQL o diagramScene
  E->>M: Texto o Blob y extensión
  M->>R: save_export con metadatos y bytes
  R->>U: Guardar como
  alt Cancela
    R-->>M: null
    M-->>E: false conserva el diálogo
  else Confirma
    R-->>M: Ruta guardada
    M->>U: notifyExport
    U->>R: open_export desde la notificación
  end
```

`modal` interpreta una cadena como error, `false` como cancelación y un resultado vacío como éxito. Durante una promesa vuelve inerte el formulario. La capacidad `default` se aplica a la ventana principal. `tauri::Manager` resuelve rutas y `OpenerExt` delega la apertura. No hay cadena de middleware web.
