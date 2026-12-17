# 3. Lienzo y grupos

## Descripción

Presenta las tablas y rutinas en una escena navegable.

## Acceso

Abre un proyecto o el ejemplo.

### 3.1 Mover y organizar

- **Ruta** Selección por arrastre → mover o agrupar
- **Handler** canvas.rs, toolbar.rs y Project::arrange
- **Modelo** Selección de Drawer, posiciones y Group.members
- **Descripción** Un grupo reúne tablas bajo un nombre y un color. Cada tabla pertenece como máximo a un grupo. El doble clic en la cabecera edita el grupo. La organización automática puede dejar cruces.

### 3.2 Ajustar una línea

- **Ruta** Arrastrar una relación o hacer clic para editarla
- **Handler** Project::scene en canvas.rs y dibujo en diagram.rs
- **Modelo** Link.offset y columnas de cada extremo
- **Descripción** El trazado se puede desplazar sin cambiar las referencias. Las dependencias discontinuas de las rutinas se calculan aparte.

## Cómo extender

1. Revisa el [flujo del editor](../../01-arquitectura/nativa.md#lectura-del-diagrama) y los archivos indicados.
2. Comprueba el área de clic, los extremos de las curvas, el minimapa y los tres formatos gráficos.
3. Ejecuta las [pruebas pertinentes](../../06-desarrollo/comandos.md).

## Archivos clave

```text
native/src/canvas.rs
native/src/diagram.rs
native/src/toolbar.rs
native/src/model.rs
```
