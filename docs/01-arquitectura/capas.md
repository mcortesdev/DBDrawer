# Flujo del editor

```mermaid
flowchart LR
    A[Inicio y preferencias] --> B[Drawer]
    B --> C[Navegación y lienzo]
    C --> D[Panel de edición]
    D --> E[Validación de Project]
    E --> F[Historial y guardado]
    F --> B
    B --> G[Vista previa y exportación]
    H[Consulta de versiones] --> B
```

El ciclo de egui procesa entradas y dibuja la pantalla. Los diálogos de edición trabajan con borradores. Al confirmar, la aplicación valida el documento y registra la modificación. Si el guardado falla, los cambios quedan en memoria. Consulta [persistencia](../03-datos/almacenamiento.md).

El lienzo y los exportadores gráficos comparten la escena del proyecto. La exportación filtra una copia antes de generar la salida. El [actualizador](nativa.md#actualizaciones-nativas) comunica estados mediante un canal y no necesita leer el documento.
