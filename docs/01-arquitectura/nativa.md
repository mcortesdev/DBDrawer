# Editor nativo de DBDrawer

## Descripción y acceso

DBDrawer utiliza Rust 2024 con eframe y egui 0.32.3 sobre OpenGL. El workspace raíz contiene [el editor](../../native/Cargo.toml). Los [iconos](../../native/assets/icons) se comparten con los instaladores. El [firmador](../../tools/signer/Cargo.toml) se compila por separado.

Desde la raíz, ejecutar `cargo run --locked --release`. Para probar sin tocar archivos reales, elegir **Ver ejemplo** en Espacios de trabajo. También se acepta una ruta de proyecto como primer argumento. El logo vuelve al inicio. La barra lateral abre los distintos editores y el botón de ayuda resume los gestos. Para un archivo existente, usar una copia antes de probar por el guardado automático.

## Flujo y archivos clave

| Área | Entrada y comportamiento |
|---|---|
| Inicio y espacios | [main.rs](../../native/src/main.rs) crea la ventana. [welcome.rs](../../native/src/welcome.rs) presenta carpetas y proyectos. [storage.rs](../../native/src/storage.rs) lista los archivos .dbdrawer del primer nivel, ordenados por ruta. |
| Motores | [engines.rs](../../native/src/engines.rs) muestra los motores de ENGINES en Nuevo proyecto y en Configuración. [edit.rs](../../native/src/edit.rs) valida y aplica la selección. |
| Documento | [model.rs](../../native/src/model.rs) deserializa y valida Project, conserva campos adicionales y convierte referencias N:M en tablas intermedias con dos claves externas. |
| Tablas, enlaces y grupos | [edit.rs](../../native/src/edit.rs) trabaja con borradores en Panel. Al aceptar, valida la copia del proyecto antes de sustituir el documento y registrar el cambio. |
| Lienzo | [canvas.rs](../../native/src/canvas.rs) calcula tarjetas, puertos, rutas y límites en Project::scene. Permite seleccionar con un rectángulo, mover varias tarjetas, arrastrar conexiones, desplazar líneas, encuadrar y navegar por el minimapa. |
| Presentación | [design.rs](../../native/src/design.rs) registra las fuentes, asigna colores y estilos de egui y define componentes compartidos. [icons.rs](../../native/src/icons.rs) asocia cada variante de Icon con un glifo de Lucide. |
| Organización | Project::arrange recorre vecinos por anchura y distribuye las tablas en filas alternas. Coloca las rutinas debajo y restablece desplazamientos de relaciones. Puede haber cruces de líneas. |
| Programación | [sql_editor.rs](../../native/src/sql_editor.rs) resalta SQL básico y ofrece hasta seis sugerencias por prefijo. La lista incluye tipos y términos del motor, tablas y columnas. SQLite admite triggers. Los demás motores también permiten procedimientos y funciones. |
| Preferencias | Prefs guarda rejilla, ajuste, visibilidad de tipos, minimapa, velocidad de zoom, motor inicial, carpetas y doce combinaciones configurables. Se comprueban las teclas y los conflictos al guardar. |
| Exportación | [export.rs](../../native/src/export.rs) filtra una copia del documento para SQL, SVG, PNG y PDF. JSON contiene el documento completo. La notificación permite abrir el resultado o su carpeta. |

## Espacios de trabajo y elección del motor

**Abrir carpeta** registra una carpeta reciente y muestra sus proyectos. La flecha vuelve a los espacios y el botón de actualización relee el directorio. La X quita una entrada de recientes sin borrar archivos. El contador muestra el total de entradas y el filtro aparece a partir de cuatro. Busca por nombre sin distinguir mayúsculas y minúsculas. La ruta completa aparece al pasar el puntero por la fila.

**Abrir proyecto** permite elegir un archivo directamente. **Nuevo proyecto** solicita un nombre y muestra seis tarjetas. El motor de Configuración aparece preseleccionado. El borde morado y la marca de verificación identifican la elección. Al pulsar **Crear proyecto** se valida el nombre y se abre un diagrama vacío. La carpeta activa se propone al guardar por primera vez. Elegir un motor en el diálogo no modifica la preferencia global. **Ver ejemplo** abre la tienda de PostgreSQL en memoria.

Los [logos SVG](../../native/assets/engines) y su [licencia](../../native/assets/engines/LICENSE) se distribuyen junto al código nativo. Rust incorpora los SVG al compilar. Cada logo se rasteriza con resvg al primer uso y se conserva como textura de egui durante la sesión. Al incorporar un motor, añadir su recurso en `engines::svg` y verificar la selección y la visibilidad del logo.

## Navegación y barra flotante

La ventana se crea sin decoraciones del sistema. [titlebar.rs](../../native/src/titlebar.rs) dibuja el logo, las pestañas abiertas, el acceso a nuevo proyecto, [Importar SQL](../02-modulos/08-importacion-sql/overview.md) y los botones de ventana. Drawer mantiene el diagrama activo y usa Tab para intercambiar el estado de los demás sin copiar los historiales. El punto dorado indica cambios pendientes. El cierre de una pestaña comprueba ese documento y el de la ventana comprueba todos.

Arrastra el espacio libre de la barra para mover la ventana o haz doble clic para maximizar y restaurar. Los bordes y esquinas inician el redimensionamiento. Desde el editor, el botón junto a Importar SQL alterna el panel lateral.

[navigation.rs](../../native/src/navigation.rs) separa las acciones de archivo, las cuatro vistas del proyecto y la exportación. Pulsar **Tablas**, **Enlaces**, **Código** o **Archivos** abre su panel. Pulsar la vista activa lo oculta. Cambiar de vista limpia el filtro. El encabezado muestra el motor y el estado de guardado. Pulsar el nombre permite renombrar el proyecto y el icono de copia abre **Guardar copia**.

- **Tablas** muestra el color de cada tabla y su número de columnas. Un clic selecciona la tarjeta en el lienzo. El doble clic y los tres puntos abren la edición. Al buscar se despliegan los grupos con coincidencias.
- **Enlaces** muestra columna de origen, destino y cardinalidad. Un clic abre el editor de la relación.
- **Código** distingue procedimientos, funciones y triggers mediante iconos y colores. Se puede filtrar por nombre o tipo, editar con un clic y cambiar la visibilidad de las rutinas en el lienzo.

[toolbar.rs](../../native/src/toolbar.rs) centra la barra flotante en el área disponible del lienzo. Permite alternar el panel, seleccionar, desplazar, crear tablas y relaciones, agrupar, organizar, cambiar el zoom, encuadrar, deshacer y rehacer. Pulsar el porcentaje restablece el zoom al 100 %. Los botones de zoom conservan el punto central. Al elegir una tabla en el panel lateral, Scene::selection_view calcula el destino con los vecinos directos identificados por Project::focus. ViewTransition interpola el centro y el zoom durante 360 ms. Al cambiar de pestaña se cancela la transición y se conserva la vista alcanzada. Consulta los [controles de la rueda](../02-modulos/03-lienzo-grupos/overview.md#35-navegar-con-la-rueda). Las acciones configurables muestran su combinación vigente al pasar el cursor. Deshacer y rehacer se deshabilitan al agotarse su historial. Cuando se reduce el ancho, los botones se compactan y el minimapa se sitúa encima de la barra.

## Lectura del diagrama

En **Ver ejemplo**, la tienda incluye tres grupos, Clientes, Ventas y Catálogo. Cada grupo del lienzo toma el color elegido en su editor. Su cabecera sirve para mover las tablas juntas. Un doble clic en ella abre la edición del grupo. Los recuadros se calculan a partir de las posiciones de sus miembros.

| Elemento | Representación y acciones |
|---|---|
| Tabla | Cabecera del color de la tabla con el número de columnas. Los tipos se alinean a la derecha. El signo `?` indica que se admite nulo y pasa al nombre si se ocultan los tipos. |
| Claves | La llave dorada indica clave primaria y el eslabón azul indica clave foránea. Una columna puede tener ambos iconos. Al pasar el cursor se muestran el nombre completo, el tipo y la referencia si existe. |
| Relación | Línea continua del color de la tabla de destino. Los extremos indican 1 y N, o dos veces 1. Al pasar el cursor se resalta la línea y se muestran ambas columnas. Un clic permite editar y el arrastre desplaza el trazado. |
| Programación | Procedimientos en morado, funciones en turquesa y triggers en dorado. Las tarjetas incluyen el tipo, nombre y hasta dos líneas de descripción o código. Una rutina deshabilitada se identifica con Inactiva. |
| Dependencia | Trazo discontinuo entre la rutina y su tabla de trigger o tablas cuyo nombre aparece como palabra en el código. Esta detección es textual y puede incluir comentarios. Estas líneas no se editan como claves foráneas. |

[diagram.rs](../../native/src/diagram.rs) compone tarjetas, grupos, textos y dependencias. [canvas.rs](../../native/src/canvas.rs) genera la escena y usa los mismos segmentos de las esquinas redondeadas para dibujar y detectar clics. [export.rs](../../native/src/export.rs) convierte los glifos de Lucide a trazados SVG, también usados en PNG y PDF. Project::focus identifica las claves y tablas conectadas directamente a la selección. Project::build_scene aplica el resaltado al lienzo y Project::scene genera las exportaciones sin selección. El minimapa distingue las tablas seleccionadas y relacionadas. Los controles interactivos, el minimapa y el resaltado del cursor quedan fuera de la exportación.

## Sistema de diseño

Al arrancar, `design::install` registra los recursos locales. Los controles usan una separación de 8 puntos y esquinas de 7 puntos. Inter Regular se usa en texto, Inter SemiBold en títulos y botones, y JetBrains Mono en SQL y tipos de datos. Los iconos utilizan su propia familia para evitar depender de los símbolos del sistema.

| Uso | Colores |
|---|---|
| Lienzo, panel, tarjeta y superficie elevada | `#101213`, `#181A1C`, `#202326`, `#292D31` |
| Texto principal y secundario | `#F1F3F5`, `#9CA3AF` |
| Acción principal, estado local y error | `#A78BFA`, `#5DD8CD`, `#FF8491` |
| Clave primaria y columna de origen de una relación | `#F5B942`, `#60A5FA`. Si coinciden prevalece la primaria. |

Para nuevas pantallas, usar `card` y `modal_title` en diálogos, `primary` y `secondary` en acciones con texto, `nav` en navegación, `tool` o `button` en acciones con icono y descripción, `search` para filtrar y `badge` para estados. Al añadir un icono, comprobar el código en el archivo lucide.css de la versión incluida. Las fuentes y sus licencias se detallan en [Stack](stack.md).

El lienzo distingue texto, títulos y tipos mediante `Face`. PNG y PDF cargan las fuentes incluidas antes de las fuentes del sistema. El SVG declara familias y pesos, sin incrustar los archivos tipográficos. Un visor externo puede sustituirlas si no están instaladas.

## Persistencia y compatibilidad

El editor usa JSON en archivos .dbdrawer. Al abrir .json o el ejemplo se pide destino en el primer guardado. Una vez asociado un .dbdrawer, los cambios confirmados, deshacer y rehacer se guardan automáticamente. El historial conserva hasta 60 estados anteriores en memoria. La escritura prepara un temporal en la misma carpeta, sincroniza y compara los bytes anteriores antes de reemplazar. Si detecta un cambio externo, usar **Guardar copia** con otro nombre. La comprobación no bloquea a otros procesos.

En el directorio de configuración del sistema se usa `com.mcortes.dbdrawer/native.json`. Si falta o no se puede leer, se intenta importar la lista de `workspaces.json` sin modificarla. Las preferencias de la interfaz Tauri permanecen separadas.

## Diálogos, configuración y exportación

[edit.rs](../../native/src/edit.rs) mantiene los borradores de los formularios. Los diálogos comparten encabezado, cierre y acciones al pie. En ventanas pequeñas se puede desplazar el cuerpo. Al cancelar se descartan los cambios del formulario.

En **Configuración**, [settings.rs](../../native/src/settings.rs) separa **General y lienzo** de **Atajos de teclado**. Se admite una tecla sola o con Ctrl. La validación compara las teclas interpretadas por egui y avisa si dos acciones coinciden. Hay que corregir los conflictos para guardar.

En **Código**, elegir procedimiento, función o trigger. El [editor SQL](../../native/src/sql_editor.rs) numera las líneas y muestra la posición del cursor y el total de caracteres. Se puede copiar el cuerpo, añadir un campo al final o aplicar una plantilla cuando el cuerpo está vacío.

En **Exportar**, [export.rs](../../native/src/export.rs) muestra la selección junto a la vista previa. SQL permite elegir tablas y rutinas. PNG, SVG y PDF permiten además incluir los recuadros de grupo independientemente de sus tablas. JSON siempre incluye el proyecto completo. SQL y JSON permiten copiar el texto generado.

La vista gráfica usa una imagen reducida. Para PDF, la vista y el archivo comparten el cálculo del tamaño de hoja, orientación, escala y distribución de páginas. Al modificar la selección, el formato o el fondo se vuelve a generar el contenido de la vista previa.

## Actualizaciones nativas

Al iniciar, [main.rs](../../native/src/main.rs) llama a [Updates::search](../../native/src/updates.rs). Un hilo consulta por HTTPS `https://github.com/mcortesdev/DBDrawer/releases/latest/download/native-latest.json` sin enviar proyectos ni credenciales. Un canal comunica el resultado a egui. Ante errores de red el editor sigue disponible. Los detalles aparecen en **Configuración → Actualizaciones**.

El sobre contiene `payload` y `signature`. Se verifica la firma Minisign de los bytes del texto antes de leer versión, tag, notas y tamaños y hashes SHA-256 por archivo. Solo se ofrece una versión estable superior a la compilada. El nombre del instalador se elige localmente y la URL se forma con el repositorio fijo y el tag validado. El manifiesto admite hasta 1 MiB y el instalador hasta 256 MiB.

**Ver actualización** abre la pestaña de ajustes. **Más tarde** oculta el aviso durante la sesión. Al confirmar, se validan y guardan las preferencias. Los cambios de proyecto sin guardar bloquean la instalación. El archivo se descarga en un directorio temporal y se verifica antes de ejecutar el instalador. Durante esta operación se bloquea la edición. Un fallo vuelve a abrir el panel. Si el instalador termina correctamente se inicia la versión instalada y se cierra la anterior. No se vuelve a abrir el proyecto automáticamente.

La primera instalación desde Tauri requiere descargar el paquete nativo. Su manifiesto es independiente de `latest.json`. Consulta [distribución y firma](../06-desarrollo/comandos.md#integración-continua) y [requisitos](../06-desarrollo/instalacion.md).

## Salidas y límites

El selector de destino propone la subcarpeta `export` del proyecto guardado. SVG se construye con la escena del lienzo. PNG usa resvg con un máximo de 50 millones de píxeles. PDF convierte el SVG a contenido vectorial con svg2pdf y pdf-writer, admite A3, A4, Carta y Oficio, ambas orientaciones y hasta 500 páginas. SQL incluye claves y rutinas habilitadas con cuerpo. Se deben revisar las dependencias de rutinas al excluir tablas. El editor no ejecuta el SQL.

La compilación local se probó en Windows. Falta validar la instalación y el reinicio con dos releases firmados en los tres sistemas. Las pruebas de formato no garantizan ejecución en los seis motores ni compatibilidad con todo archivo histórico.

## Cómo extender

1. Para agregar datos, revisar los valores predeterminados, la serialización, Project::validate y la lectura de proyectos anteriores.
2. Añadir acciones a Drawer y Panel. Mantener los cambios de documento en el flujo de validación e historial. Para nuevos atajos, revisar SHORTCUTS y la migración de preferencias.
3. Para cambios visuales, comprobar Project::scene, los componentes de diagram.rs y las tres exportaciones gráficas. Al cambiar las alturas de fila, revisar también los puntos de conexión y la detección del cursor. Para nuevos motores, revisar tipos, términos SQL, formularios, validación y generación de sentencias.
4. Ampliar [las pruebas](../../native/src/tests.rs) y los casos internos de exportación y SQL. Seguir los [comandos](../06-desarrollo/comandos.md).
