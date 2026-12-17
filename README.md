# <img src="src/assets/dbdrawer.svg" alt="" width="32" height="32"> DBDrawer

**Versión nativa en desarrollo.** Ejecuta `cargo run --locked --release` desde la raíz y elige **Ver ejemplo**. Para probar proyectos existentes, abre una copia porque el editor guarda cambios automáticamente. Consulta la [guía nativa](docs/01-arquitectura/nativa.md), la [medición previa](docs/06-desarrollo/consumo-1.0.1.md) y la [comparación](docs/06-desarrollo/consumo-nativo.md). El resto de esta guía describe la versión estable con Tauri.

[Documentación técnica y mapa del código](docs/README.md)

Editor visual de esquemas en español con Tauri 2 y JavaScript. El frontend está en `src` y se sirve directamente, sin instalación de paquetes de Node.

![Editor con el esquema de tienda](docs/editor.png)

## Ejecución

Desde la raíz del proyecto, con Rust y las herramientas de compilación de Tauri instaladas, ejecuta `cargo run --manifest-path src-tauri/Cargo.toml`. En Windows se requiere WebView2. Para revisar solo el frontend abre `src/index.html` en Edge.

## Actualizaciones de escritorio

En la [edición nativa](docs/01-arquitectura/nativa.md#actualizaciones-nativas), abre **Configuración → Actualizaciones** o el botón de actualización de Espacios de trabajo. La búsqueda también se hace al abrir la aplicación. Revisa las notas, guarda los cambios del proyecto y pulsa **Instalar y reiniciar**. Para pasar de Tauri a Rust se requiere una primera instalación manual.

### Edición anterior con Tauri

Al abrir DBDrawer se consulta en segundo plano el último release público de GitHub. Desde el editor, abre **Configuración → Actualizaciones** para ver la versión instalada y pulsar **Buscar actualizaciones**. Si hay una versión superior, pulsa **Actualizar** y elige **Más tarde** o **Guardar e instalar**. Esta última opción guarda los ajustes pendientes antes de reiniciar.

En **Espacios de trabajo**, despliega **Notas de la versión** en el aviso para leer los cambios sin iniciar la descarga. También se muestran al confirmar con **Instalar y reiniciar** y en **Configuración → Actualizaciones**. Si la versión no incluye notas, puedes instalarla igualmente. La aplicación verifica el paquete firmado antes de instalarlo. Si trabajas sin conexión, puedes seguir usando tus proyectos.

La primera versión que incluye este mecanismo requiere [instalación manual](https://github.com/mcortesdev/DBDrawer/releases/latest). La versión web no busca actualizaciones.

## Espacios de trabajo

La app de escritorio abre el selector de espacios. **Nuevo espacio** crea una subcarpeta en la ubicación elegida y **Abrir carpeta** registra una carpeta existente. Puedes usar carpetas locales de OneDrive o Dropbox. La sincronización depende de su cliente de escritorio.

![Espacios con datos ilustrativos](docs/espacios.png)

Dentro de un espacio, cada proyecto se guarda en su propio archivo JSON con extensión `.dbdrawer`. Los proyectos se enumeran directamente en la carpeta, sin recorrer subcarpetas. **Importar JSON** crea una copia y **Recuperar** permite conservar el último diagrama local de la versión anterior. El logo del editor vuelve a los proyectos. Quitar una carpeta de recientes conserva sus archivos.

También puedes crear o abrir proyectos sueltos. El nombre visible puede cambiar sin mover el archivo. Pulsa el nombre del proyecto para ver su ruta, exportar JSON o guardar una copia. Evita editar el mismo archivo desde dos dispositivos simultáneamente. Si el archivo cambió en disco, el editor ofrece guardar una copia.

El modo navegador mantiene el almacenamiento local anterior y no tiene acceso a los espacios de escritorio.

## Uso

- **Nuevo proyecto** abre el selector de motor. **Continuar** crea un diagrama vacío. **Ver ejemplos** permite crear un proyecto basado en la tienda de ejemplo.
- Haz doble clic en una tabla para cambiar su nombre, color y columnas. PK marca la clave primaria y NN hace obligatorio el campo.
- Pasa el cursor sobre una tabla y arrastra un punto rosa hasta una columna compatible, marcada en verde. Uno de los extremos debe ser una clave primaria simple del mismo tipo. Pulsa Escape para cancelar. También puedes usar **Crear relación** en la barra inferior.
- Haz clic en la línea de una relación o en sus marcas **1** y **N** para modificar sus extremos o eliminarla.
- Arrastra un tramo vertical a la izquierda o derecha, o uno horizontal hacia arriba o abajo. Escape cancela el ajuste. Para volver al trazado original, haz clic en la línea, marca **Restaurar recorrido automático** y guarda. El recorrido se conserva en el JSON y no cambia el SQL.
- Al crear o editar una relación, selecciona **Uno a uno (1:1)**, **Uno a muchos (1:N)** o **Muchos a muchos (N:M)**. En 1:N la marca N corresponde a la clave foránea. En 1:1 el SQL añade una restricción de unicidad si hace falta. En N:M selecciona las claves primarias simples de ambas tablas. Al guardar, el lienzo muestra una tabla intermedia editable con clave primaria compuesta y dos relaciones 1:N. Puedes deshacer la creación completa con Ctrl+Z. Al abrir un diagrama anterior, cada línea N:M se convierte automáticamente en su tabla intermedia.
- Con **Seleccionar**, arrastra sobre el fondo para marcar tablas y mueve el grupo desde cualquiera de ellas. Mayús + clic añade o quita tablas. Escape cancela el arrastre o limpia la selección.
- Para desplazar el lienzo, usa **Mover lienzo** o arrastra con el botón central. Usa la rueda para ajustar el zoom. Ctrl+F enfoca el filtro, Ctrl+Z deshace y Ctrl+Y rehace.
- **Organizar tablas** en la barra inferior distribuye las tablas sin superponerlas y busca reducir los cruces entre relaciones. Ctrl+Z recupera las posiciones anteriores.
- El editor guarda automáticamente los cambios en disco. **Guardar** o Ctrl+S verifica el guardado del proyecto activo.
- **Exportar SQL** muestra el DDL antes de descargarlo. Cada motor tiene un selector de tipos comunes. Supabase comparte los de PostgreSQL. SQLite ofrece las cinco afinidades y MariaDB incluye UUID para versiones desde 10.7. Los tipos anteriores fuera del catálogo aparecen como «actual» solo en su columna. El editor no se conecta a servidores ni ejecuta consultas.

![Selector de motor](docs/selector.png)

## Programación

Pulsa **Programación** o la tecla **3**. Usa **Nuevo** o el signo **+** de una categoría. Haz clic en un objeto para editarlo o usa sus tres puntos para duplicarlo o eliminarlo. El buscador filtra por nombre, categoría, descripción y resumen del objeto.

- Para un trigger, elige la tabla, el momento y el evento. Al renombrar la tabla se conserva el vínculo. Al eliminarla se avisa de los triggers asociados que también se eliminarán.
- Para un procedimiento o una función, añade los parámetros por filas. Las opciones de dirección, tipos y valores predeterminados dependen del motor. Usa **Editar como SQL** para firmas personalizadas. Las funciones también tienen tipo de retorno. En SQLite solo se ofrecen triggers.
- Monaco Editor resalta el SQL. Pulsa **Ctrl+Espacio** para ver sugerencias del motor, tablas, columnas, parámetros y rutinas del proyecto. En `SELECT p. FROM productos AS p`, coloca el cursor después del punto para consultar las columnas de `productos`.
- Elige una tabla y una plantilla para insertar un bloque en el cursor o sustituir la selección. En los triggers se usa la tabla vinculada. **Alt+Mayús+F** formatea la selección o, si está vacía, el código completo. Para bloques procedimentales que el formateador no reconozca, selecciona una sentencia individual.
- Puedes guardar un borrador sin código y marcarlo como inactivo. El botón **Guardar** del editor o Ctrl+S conserva el objeto en el proyecto.

### Elegir dónde guardar una exportación

En la aplicación de escritorio, **Guardar como** permite cambiar la carpeta y el nombre de las exportaciones SQL, PNG, SVG, PDF y JSON. DBDrawer crea la subcarpeta `export` junto al archivo `.dbdrawer` y la propone en cada exportación. Por ejemplo, para `Ventas/tienda.dbdrawer` propone `Ventas/export/tienda.pdf`. Si no puede crear la subcarpeta, abre la carpeta del proyecto. Si el proyecto todavía no tiene archivo, propone Documentos. Cancelar el diálogo conserva la selección de exportación.

Al terminar, la notificación muestra la ruta final. Pulsa **Abrir archivo** para verlo con la aplicación predeterminada o **Abrir carpeta** para ver su ubicación. La notificación se cierra a los 15 segundos. El tiempo se pausa mientras el puntero o el foco del teclado estén sobre ella.

### Exportar el diagrama como imagen

Pulsa **Exportar** en la barra izquierda y elige **Imagen**, o usa **Ctrl + Shift + X**. Marca tablas, grupos, triggers, procedimientos y funciones. La selección inicial refleja la visibilidad de Programación en el lienzo. También puedes incluir objetos ocultos o inactivos.

Marca un grupo para seleccionar todas sus tablas. Si quitas alguna, el recuadro se ajusta a las que quedan. Desactiva **Recuadros de grupos** para conservar las tablas sin sus marcos. La imagen se encuadra alrededor de la selección y solo muestra conexiones entre objetos incluidos. El zoom y el desplazamiento del lienzo no afectan a la imagen.

Elige **PNG** a 1×, 2× o 3×, o **SVG**. La pestaña **PDF** comparte la selección con **Imagen**. Puedes cambiar el fondo y la cuadrícula de forma independiente. Para dejar vacío el espacio entre las tarjetas, activa **Fondo transparente** y desactiva **Cuadrícula**.

En **Exportar → PDF** elige A0 a A5, Carta, Legal o Tabloide y la orientación horizontal o vertical. Por defecto se usa A4 horizontal con márgenes de 10 mm. **Al diagrama** conserva la hoja del tamaño de la selección sin márgenes adicionales.

- **Ajustar a una página** centra la selección y conserva las proporciones.
- **Dividir en varias páginas** muestra las hojas en la vista previa. La escala automática intenta colocar los cortes entre las tarjetas. Puedes elegir una escala del 25 % al 400 %. Si toda la selección cabe a esa escala, se genera una sola hoja. Reduce la escala si se superan las 256 páginas.
- Para armar el diagrama impreso, imprime a tamaño real y coloca las páginas de izquierda a derecha, fila por fila. Recorta los márgenes antes de unirlas. Algunas tarjetas pueden quedar divididas entre hojas.

El PDF conserva el texto seleccionable y los gráficos vectoriales. La fuente integrada cubre el alfabeto latino. Los lectores de PDF suelen mostrar en blanco las áreas transparentes.

![Exportación del diagrama en PDF](docs/exportar-pdf.png)

![Vista previa de la exportación como imagen](docs/exportar-imagen.png)

### Exportar objetos de Programación

Escribe el cuerpo en el dialecto del motor elegido. Puedes usar sentencias sueltas o un bloque completo `BEGIN … END`. Deja fuera la declaración `CREATE` y los separadores del cliente. DBDrawer genera la firma a partir del nombre, los parámetros y el retorno. En PostgreSQL, los parámetros de salida determinan el retorno cuando se declaran `OUT` o `INOUT`.

Pulsa **Exportar** debajo de **Programación** en la barra izquierda o usa **Ctrl + Shift + E**. En **SQL** puedes seleccionar todo, marcar una categoría, elegir grupos de tablas u objetos individuales. Al abrir el selector se incluyen todos los objetos disponibles. Los inactivos y los que carecen de código aparecen deshabilitados. La vista previa cambia con cada selección y coincide con el archivo descargado. La selección de **SQL** es independiente de la de **Imagen** y **PDF**.

Las claves foráneas solo se generan si incluyes ambas tablas. Puedes exportar un trigger sin crear su tabla si ya existe en el destino. Revisa los avisos de dependencias y la sintaxis de los cuerpos antes de aplicar el script.

![Selección de tablas y objetos de programación para exportar SQL](docs/exportar-sql.png)

- **PostgreSQL y Supabase** usan PL/pgSQL. Cada trigger tiene una función auxiliar. Si el cuerpo del trigger carece de un retorno final, el exportador añade `RETURN OLD` para eliminaciones o `RETURN NEW` para las demás operaciones.
- **MySQL y MariaDB** generan un script para clientes compatibles con `DELIMITER`.
- **SQL Server** separa lotes con `GO` y usa el esquema `dbo` para funciones y procedimientos.
- **SQLite** incluye triggers y mantiene las claves foráneas dentro de las tablas.

Las pruebas de generación se ejecutan con `node tools/program-export.test.mjs` en Node 24.

![Sugerencias de columnas en Monaco Editor](docs/sugerencias.png)

### Programación en el lienzo

Las tarjetas de color ámbar representan triggers, las moradas procedimientos y las verdes funciones. Arrastra una tarjeta para moverla o haz doble clic para editarla. Pasa el puntero sobre una tabla o tarjeta para destacar sus dependencias. El botón con el número de objetos al pie del panel permite ocultarlos o volver a mostrarlos. El menú de cada objeto permite centrarlo.

Las flechas discontinuas van de la tabla al trigger que activa y del programa a las tablas que lee o modifica. El vínculo de activación se conserva por identificador. Las demás dependencias se deducen del texto SQL al guardar, buscando nombres de tablas del proyecto en operaciones habituales como `FROM`, `JOIN`, `INSERT INTO`, `UPDATE` y `DELETE FROM`. Si renombras una tabla, actualiza también las referencias en el código. Las consultas dinámicas, los alias complejos y las expresiones de tabla comunes pueden requerir revisión.

En **Ver ejemplos**, abre la tienda para explorar `sp_cambiar_ciudad`, `fn_total_pedido` y `trg_validar_stock`.

![Tienda de ejemplo con objetos de Programación](docs/lienzo-programacion.png)

Monaco, el formateador y la exportación PDF funcionan sin conexión. Los archivos de `src/vendor` se incluyen en la aplicación. Para regenerarlos, ejecuta `npm ci` y después `npm run build:editor` y `npm run build:pdf` desde la raíz del proyecto.

## Configuración

En **Ajustes**, encima de **Ayuda**, puedes elegir el motor de los proyectos nuevos, la velocidad de la rueda y las opciones del lienzo. La alineación solo afecta a las tablas que muevas. Las preferencias se guardan en el dispositivo y quedan fuera del JSON del diagrama. Para volver a los valores iniciales pulsa **Restablecer** y **Guardar**.

![Preferencias del editor](docs/ajustes.png)

## Grupos

Selecciona dos o más tablas y pulsa **Ctrl + G** o **Agrupar tablas** en la barra inferior. Asigna un nombre y un color. Arrastra el encabezado para mover el conjunto. Haz doble clic en el título o usa los tres puntos para editar el grupo y sus integrantes. Cada tabla puede pertenecer a un grupo. **Desagrupar** conserva las tablas y relaciones. Los grupos se guardan en el JSON y no modifican el SQL.

![Grupos del catálogo y los pedidos](docs/grupos.png)

En el panel **Tablas**, pulsa el encabezado de un grupo para expandirlo o contraerlo sin afectar al lienzo. Las demás tablas aparecen en **Sin grupo**. Busca por nombre de tabla o de grupo. Al borrar la búsqueda, se recupera el estado anterior de cada sección mientras el proyecto siga abierto.

## Atajos de teclado

En **Ajustes → Atajos de teclado**, selecciona un campo de la barra lateral o inferior y pulsa la combinación deseada. Retroceso o Supr elimina la asignación. Los avisos señalan las combinaciones duplicadas entre ambas barras y los conflictos con Ctrl+F. Los atajos se guardan localmente. Las combinaciones reservadas por el sistema operativo pueden no llegar al editor.

| Acción | Tecla inicial |
| --- | --- |
| Nuevo | Ctrl + N |
| Abrir | Ctrl + O |
| Guardar | Ctrl + S |
| Tablas | 1 |
| Relaciones | 2 |
| Programación | 3 |
| Exportar SQL | Ctrl + Shift + E |
| Exportar imagen | Ctrl + Shift + X |
| Configuración | Ctrl + , |
| Ayuda | F1 |
| Alternar panel | B |
| Seleccionar | V |
| Mover lienzo | H |
| Nueva tabla | T |
| Crear relación | R |
| Agrupar tablas | Ctrl + G |
| Organizar tablas | A |
| Alejar | - |
| Zoom al 100 % | 0 |
| Acercar | + |
| Ajustar al lienzo | F |
| Deshacer | Ctrl + Z |
| Rehacer | Ctrl + Y |

![Editor de atajos](docs/atajos.png)

## Compilación en GitHub Actions

El flujo **Compilar DBDrawer** genera instaladores al subir un tag de versión a GitHub. Por ejemplo, `v1.2.3`, `1.2.3` y `release/v1.2.3` producen DBDrawer `1.2.3` en las tres plataformas. La versión se aplica durante la compilación, sin crear commits. Los cambios en ramas y la eliminación de tags no generan instaladores.

Cuando se completan las tres compilaciones nativas, el flujo publica un **GitHub Release** con notas automáticas, EXE para Windows x64, DEB para Linux x64, PKG universal para macOS y el manifiesto firmado `native-latest.json`. Antes del primer tag, [revisa la clave de firma en Actions](docs/06-desarrollo/comandos.md#firma-de-actualizaciones).

Consulta [cómo publicar una versión](docs/06-desarrollo/comandos.md#integración-continua).
