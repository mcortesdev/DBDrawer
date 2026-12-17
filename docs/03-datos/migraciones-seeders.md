# Compatibilidad y proyecto de ejemplo

Al abrir un documento con una referencia N:M directa, el editor convierte el enlace en una tabla intermedia con dos referencias. La prueba `junction` cubre esta conversión y la creación desde el editor.

La primera instalación desde DBDrawer 1 requiere el [paquete nativo](../06-desarrollo/instalacion.md). Si falta `native.json` o no puede leerse, `Prefs::load` intenta recuperar las rutas de `workspaces.json` sin modificar el archivo anterior.

Antes de editar un proyecto antiguo, conserva una copia. `Project::parse` deserializa y valida el [modelo](modelos.md). Los campos adicionales se conservan, pero un documento que incumpla las reglas actuales puede fallar al abrir. Los archivos JSON importados y el [ejemplo de tienda](../../native/tienda_online.dbdrawer) requieren elegir destino en el primer guardado.

**Ver ejemplo** carga el documento incorporado al compilar. La prueba `roundtrip` verifica seis tablas, cinco referencias, tres rutinas y la conservación de un campo adicional. Al cambiar el formato, añade pruebas en [tests.rs](../../native/src/tests.rs) y revisa los proyectos existentes.
