# Arquitectura de DBDrawer

El [workspace de Cargo](../../Cargo.toml) compila una aplicación local de escritorio. [main.rs](../../native/src/main.rs) inicia eframe, carga las preferencias, registra fuentes e iconos y crea el estado `Drawer`. Sin argumentos abre Espacios de trabajo. Si recibe una ruta, intenta cargar ese proyecto.

La interfaz y el documento comparten proceso. El actualizador usa un hilo de trabajo y un canal de eventos. Las operaciones de archivos se realizan desde Rust con diálogos del sistema.

| Área | Rutas |
|---|---|
| Aplicación y ejemplo | [Código Rust](../../native/src), [tienda](../../native/tienda_online.dbdrawer) |
| Recursos | [Fuentes](../../native/assets/fonts), [iconos](../../native/assets/icons), [motores](../../native/assets/engines) |
| Distribución | [Workflow por tag](../../.github/workflows/desktop.yml), [herramientas](../../tools), [firmador independiente](../../tools/signer/Cargo.toml) |

Consulta las [capas](capas.md), el [mapa de funciones](nativa.md) y las [dependencias](stack.md).
