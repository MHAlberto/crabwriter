<p align="center">
  <img src="assets/brand/icon.png" width="100" alt="Cangrejo rojo con pluma y cuaderno">
</p>
<h1 align="center">CrabWriter</h1>
<p align="center"><strong>Escribe a tu ritmo.</strong> Organiza capítulos, revisa en español de México y conserva tus libros en tu equipo.</p>
<p align="center">
  <a href="https://mhalberto.github.io/crabwriter/#descargas"><strong>Descargar para Windows, Linux y macOS</strong></a> &nbsp;·&nbsp;
  <a href="docs/GALERIA.md">Ver la galería</a> &nbsp;·&nbsp;
  <a href="CHANGELOG.md">Novedades</a>
</p>

<table>
<tr>
<td width="50%" valign="top"><a href="docs/screenshots/seleccion.png"><img src="docs/screenshots/seleccion.png" width="100%" alt="Frase seleccionada con la barra de formato abierta"></a><br><strong>Barra flotante</strong></td>
<td width="50%" valign="top"><a href="docs/screenshots/proyecto-noche.png"><img src="docs/screenshots/proyecto-noche.png" width="100%" alt="La casa del viento con su portada y sus capítulos"></a><br><strong>Capítulos en modo oscuro</strong></td>
</tr>
</table>

CrabWriter abre una hoja en blanco o el último capítulo que estabas escribiendo. Funciona sin cuenta, sin conexión y sin telemetría. Puedes guardar un libro completo en un archivo **.cw** o trabajar directamente con Markdown y texto plano.

## Novedades de la 0.4.2

**Ctrl+Mayús+2** inserta una raya en el cursor, incluso en medio del párrafo. **Ctrl+Mayús+4** deja el cursor entre « y ». Con texto seleccionado, la raya va al inicio del fragmento y las comillas lo rodean. En macOS usa ⌘ en lugar de Ctrl.

[Ver todos los atajos de diálogo](#escribir-diálogo-en-español)

## Novedades de la 0.4.1

Para guardar una copia del documento, abre **Exportar**. Para reunir capítulos, abre **Proyectos**, activa **Organizar**, marca los capítulos que quieras y pulsa **Exportar proyecto**. Si dejas todas las casillas vacías, se incluye el libro completo.

Revisa el título y el alcance, elige el formato y pulsa **Exportar** para indicar un nombre nuevo. **Esc** vuelve al proyecto con la selección intacta. En PDF y Typst, abre **Página, tipografía y portadilla** para ajustar la composición. El PDF y la vista previa requieren Typst instalado.

## Novedades de la 0.4.0

[![Tablero de escenas del capítulo](docs/screenshots/tablero-escenas.png)](docs/GALERIA.md)

- **Importar Word**. En Archivo puedes abrir un DOCX y revisar qué se omitirá antes de crear una copia independiente.
- **Comentarios**. Selecciona un fragmento y abre Notas para iniciar una conversación, responder, resolver o volver a vincular la cita.
- **Control de cambios**. En Revisiones compara con la hoja, acepta o recupera cada párrafo y filtra los pendientes. La revisión se puede continuar al reiniciar.
- **Vista previa**. En Exportar elige Novela, Manuscrito o Revisión y comprueba la composición página por página con Typst.
- **Reemplazar en el libro**. Abre un capítulo .cw y ve a Proyectos. Selecciona las apariciones que quieras sustituir. Se guarda un respaldo y puedes deshacer el último lote.
- **Tablero de escenas**. En Proyectos, abre el tablero del capítulo, reordena tarjetas, edita sus fichas y filtra por estado o punto de vista.

La importación conserva texto y formato básico. Se omiten objetos, notas e historial de Word. El seguimiento de cambios funciona entre revisiones locales. [Alcance y límites de las herramientas editoriales](docs/adr/0018-edicion.md).

## Escritura y sesiones

[![Comparación de dos versiones de un capítulo](docs/screenshots/columnas.png)](docs/GALERIA.md)

- **Revisiones** permite nombrar un final alternativo, protegerlo como favorito y compararlo en dos columnas con la hoja o con otra revisión. Frente a la hoja, acepta cambios o recupera un bloque. Ctrl+Z deshace la restauración del título y el cuerpo.
- **Proyectos** reúne el historial del libro, la lectura continua de sus capítulos, las sinopsis, los estados de revisión y las fichas de personajes, relaciones, organizaciones, objetos y vocabulario. Divide escenas en el cursor y reordénalas con el ratón o con Subir y Bajar.
- **Escritura** ofrece ayudas opcionales para continuar diálogos con Enter, usar «comillas» y separar palabras después de signos. Mayús+Enter evita la raya. En Ortografía puedes activar por separado ortografía, gramática y estilo. Las sugerencias de estilo son orientativas.
- **Sesión** incluye un sprint sin descanso. Ctrl+Shift+W activa la escritura a ciegas y Esc revela el texto. En Apariencia puedes suavizar la tinta nocturna, atenuar la cabecera y reducir el movimiento.
- **Estadísticas y Calendario** muestran el crecimiento neto, el tiempo estimado de edición, las semanas y meses comparados y los intervalos completados. Busca sesiones por título o fecha y exporta el alcance elegido a CSV. Consultar los informes conserva la sesión en curso.

El tiempo de escena corresponde a su posición histórica. Las eliminaciones cuentan las reducciones en el número de palabras. El tiempo de edición se estima a partir de las operaciones del editor. Los informes detallados comienzan al actualizar. [Cómo se calculan los datos y qué se guarda](docs/adr/0016-sesiones-y-novela.md).

## Tiempo de escritura

Pulsa el reloj junto al recuento de palabras o usa **Ctrl+T** (⌘+T en Mac). El reloj empieza al editar. Se pausa al salir de la hoja o al alcanzar el límite de inactividad que eliges en Apariencia. Al regresar a un capítulo recuperas sus minutos y palabras hasta cerrar la aplicación. **Nueva sesión** reinicia ese contador y conserva el historial del calendario.

Para escribir por intervalos, elige **15/3, 25/5 o 50/10 minutos** o ajusta ambas duraciones. El Pomodoro cuenta hacia atrás aunque dejes de teclear. Puedes pausarlo, reanudarlo o terminarlo. Al acabar, el descanso empieza en silencio. En el calendario puedes consultar el tiempo activo del mes o elegir una fecha y filtrar por documento o proyecto.

| Sesión del documento | Pomodoro en curso |
| --- | --- |
| ![Tiempo activo, palabras y duración de los intervalos](docs/screenshots/sesion.png) | ![Progreso y controles de pausa en modo oscuro](docs/screenshots/intervalo.png) |

## Comparar versiones y consultar el tiempo del libro

En **Revisiones** (Ctrl+Shift+V o ⌘+Shift+V), pulsa **Guardar revisión** antes de reescribir. Elige una fecha y pulsa **Comparar**. En **Palabras** verás lo eliminado tachado y lo añadido subrayado, con su contexto. **Líneas** muestra renglones completos. Comparar deja intacta la hoja. Puedes exportar el guardado o restaurarlo.

Cada texto conserva hasta 10 revisiones manuales y 30 automáticas en el perfil local, además de las favoritas. **Proyectos** suma el tiempo de escritura del libro y de cada capítulo. En **Calendario**, elige **Tiempo** y pulsa una fecha para ver cuánto dedicaste a cada texto. El historial de tiempo y las revisiones se quedan en el perfil de este equipo.

[Ver la comparación](docs/screenshots/revision-comparada.png) · [Ver el calendario por tiempo](docs/screenshots/calendario.png)

## Edición y revisión en la 0.3

- **Un Enter por párrafo.** En Apariencia ajusta *Entre párrafos* por separado del interlineado. El valor inicial equivale al 65 % del tamaño de letra. Con cero recuperas la vista anterior. Las líneas vacías que ya tengas se respetan.
- **Imágenes dentro de la hoja.** Copia una captura y pulsa Ctrl+V (⌘+V en Mac). Si también hay texto en el portapapeles, usa **Escritura → Pegar imagen** o Ctrl+J (⌘+J). Edita la descripción dentro de los primeros corchetes. Conserva el identificador y deja la referencia en su propio renglón. Para quitarla, borra esa línea. Ctrl+Z deshace la operación.
- **Correcciones con contexto.** El rojo indica una palabra desconocida. El amarillo señala una posible corrección de tilde, concordancia, espacio o signo. Haz clic derecho para leer la explicación y decidir. El diccionario y las reglas trabajan en tu equipo.
- **Compromiso.** Elige una meta rápida o ajusta las cifras. El límite es obligatorio y F12 termina la sesión.

| [Apariencia](docs/screenshots/apariencia-noche.png) | [Ortografía](docs/screenshots/ortografia-noche.png) |
| --- | --- |
| ![Vista previa de tipografía y separación](docs/screenshots/apariencia-noche.png) | ![Revisión local con dos clases de aviso](docs/screenshots/ortografia-noche.png) |

Las imágenes viajan dentro del Markdown y del proyecto .cw. PDF, Typst, EPUB y DOCX admiten las ilustraciones. Al exportar a TXT se usa la descripción. Consulta [límites y conservación](docs/adr/0013-escritura.md) y el [análisis comparativo](docs/ESCRITURA-03.md).

## Del borrador a la revisión

<table>
<tr>
<td width="50%" valign="top"><a href="docs/screenshots/notas.png"><img src="docs/screenshots/notas.png" width="100%" alt="Selección y panel lateral de notas sobre papel sepia"></a><br><strong>Notas al margen</strong></td>
<td width="50%" valign="top"><a href="docs/screenshots/corregir-en-texto.png"><img src="docs/screenshots/corregir-en-texto.png" width="100%" alt="Sugerencias debajo de una palabra marcada en rojo"></a><br><strong>Corrección en la hoja</strong></td>
</tr>
</table>

Selecciona una frase para dejarte una nota. Pulsa el botón derecho sobre una palabra subrayada para corregirla. En concentración, las marcas esperan hasta que salgas del modo. Si quieres recuperar un párrafo, compara las revisiones antes de restaurar.

<table>
<tr>
<td width="50%" valign="top"><a href="docs/screenshots/analisis.png"><img src="docs/screenshots/analisis.png" width="100%" alt="Tiempo de lectura, longitud de oraciones y variedad del vocabulario"></a><br><strong>Análisis del texto</strong></td>
<td width="50%" valign="top"><a href="docs/screenshots/entrega.png"><img src="docs/screenshots/entrega.png" width="100%" alt="Actividad en diciembre y día de descanso del proyecto"></a><br><strong>Calendario de entrega</strong></td>
</tr>
</table>

Fija una fecha de entrega y los días que puedes escribir. El calendario calcula cuánto queda para hoy. En Análisis puedes consultar cuánto tarda en leerse el capítulo y qué palabras se repiten.

**[Explorar la galería completa →](docs/GALERIA.md)**

## Escribir diálogo en español

Abre **Escritura → Diálogo y puntuación en español** o busca los comandos en la paleta. Los atajos usan Ctrl en Windows y Linux y ⌘ en macOS. Puedes reasignarlos en Atajos.

- **Ctrl+Mayús+2** inserta la raya en el cursor o al inicio del fragmento seleccionado. En la 0.4.2, si escribes en medio de una frase, el inicio del párrafo queda intacto. Puedes convertir un guion inicial `-` o `--` colocando el cursor junto a él o incluyéndolo al principio de la selección.
- **Ctrl+Mayús+3** inserta una raya en el cursor. Puedes usarla para las intervenciones del narrador, como en «—¿Vienes? —preguntó Inés».
- **Ctrl+Mayús+4** rodea la selección con comillas españolas. Si no seleccionas texto, el cursor queda entre « y ».
- **Ctrl+Mayús+5** y **Ctrl+Mayús+6** insertan los pares ¿? y ¡!. **Ctrl+Mayús+7** inserta … y **Ctrl+Mayús+8** y **Ctrl+Mayús+9** insertan - y --.

Cada comando se puede deshacer. Los guiones que escribes normalmente conservan su función en listas Markdown y palabras compuestas.

## Empezar con CrabWriter

1. [Elige tu instalador o paquete portátil](https://mhalberto.github.io/crabwriter/#descargas). En [GitHub Releases](https://github.com/MHAlberto/crabwriter/releases) encontrarás los archivos y sus huellas SHA-256.
2. Abre un borrador con **Ctrl+N** o descarga [Mi primer libro.cw](examples/Mi%20primer%20libro.cw) y ábrelo con **Ctrl+O**. En macOS usa **⌘** en lugar de Ctrl.
3. Pulsa **Ctrl+M** para abrir el menú y **Esc** para volver a la hoja. El autoguardado modifica el archivo abierto. Usa **Ctrl+Shift+S** para trabajar sobre una copia.

> [!IMPORTANT]
> **Versión 0.4.2.** Antes de actualizar, cierra la aplicación y [respalda el perfil y tus libros](docs/STORAGE.md). La 0.4.2 conserva el esquema 9 de la 0.4.0. Las versiones anteriores a la 0.4.0 no pueden abrir el perfil migrado. Solo las copias **.cw.age** están cifradas. Los instaladores aún carecen de firma de distribución y notarización.

<details>
<summary><strong>Manual de uso y atajos de teclado</strong></summary>

### Qué puedes hacer desde el menú

- **Archivo** incluye Primeros pasos. Para proteger un proyecto abre Copias de proyecto con contraseña. Crea un archivo nuevo .cw.age con una contraseña de 12 caracteres o más. Descifrar requiere la contraseña y un destino .cw nuevo. **El original, las notas, el perfil y los respaldos automáticos permanecen sin cifrar.**
- **Revisiones** muestra las diferencias antes de restaurar y permite exportar la versión elegida en Markdown. Para guardar otra copia al trabajar, elige una carpeta fuera del perfil. Los respaldos de sesiones anteriores se conservan.
- **Biblioteca** busca dentro de los textos y capítulos registrados. Organiza entradas con carpetas, colecciones y etiquetas. La papelera es reversible y deja los archivos en su ubicación.
- **Proyectos** permite elegir una portada local, arrastrar capítulos al organizarlos, guardar fichas y ordenar sucesos por fecha. En Plan de escritura y entrega selecciona los días, la fecha límite y el total de palabras. Calendario calcula lo que falta hoy. El proyecto pasa al formato .cw 2 al guardar fichas o un plan.
- **Escritura** incluye notas al margen (Ctrl+Shift+C), lectura en voz alta (Ctrl+Shift+Q), temporizador de escritura y descanso, lluvia y mar. Las notas guardadas se quedan en el perfil. El lector utiliza la voz del sistema. En Linux se requieren espeak-ng para voz y aplay para ambiente.
- **Apariencia** permite cambiar el margen, el papel y las guías de página. Los folios son una referencia visual. Para el PDF y la fuente Typst puedes ajustar tamaño, margen, cuerpo de letra y portadilla en Exportar.
- **Análisis** propone correcciones puntuales de concordancia, repetición y puntuación, y estima cuántas palabras están en diálogo. El glosario de clic derecho incluye 28 entradas propias. **Estadísticas** incluye un mapa anual y agrupa palabras por la hora de inicio de cada sesión que dispone de ese dato.
- **Actualizar** permite buscar un instalador anterior. Conserva un perfil compatible para usarlo. Reinstalar el ejecutable no revierte los datos.

### Menú único y ortografía

Pulsa **Ctrl+M** para ver las doce secciones. En una ventana estrecha se eligen en el desplegable superior. Usa **Esc** o **Volver al texto** para retomar la edición.

En **Ortografía** (Ctrl+Shift+O) puedes aplicar una sugerencia, ir al texto, omitir una palabra o añadirla a tu vocabulario. Haz clic derecho sobre la línea ondulada roja para corregir la palabra sin salir de la hoja. Ctrl+Z deshace la sustitución en la hoja. El [diccionario de español de México](https://github.com/wooorm/dictionaries/tree/8cfea406b505e4d7df52d5a19bce525df98c54ab/dictionaries/es-MX) funciona sin conexión. El subrayado cubre el cuerpo completo y las sugerencias se calculan en grupos de 32. En el panel usa F7 y Mayús+F7 para recorrer las apariciones y abre Omisiones temporales para reincorporar palabras. Puede haber nombres propios válidos entre los resultados.

En **Escritura → Cuándo revisar** elige cuándo ver las marcas. Por defecto aparecen tras una pausa y se ocultan en concentración hasta volver a la escritura normal. También puedes mantenerlas durante la concentración o revisar únicamente al abrir Ortografía. La preferencia se guarda con la vista del documento.

### Actualizar desde la aplicación

Abre **Actualizar → Buscar actualizaciones** (Ctrl+Shift+Y abre la sección). Solo al solicitarlo, la app consulta las publicaciones oficiales de GitHub mediante curl del sistema. Una versión de desarrollo admite preliminares. Si hay una publicación posterior, elige **Descargar y verificar** y luego **Guardar, cerrar e instalar**. El instalador permanece en Descargas. Si falla el guardado, resuelve el conflicto antes de volver a intentarlo. En Windows la instalación es por usuario. Una copia portátil en otra ubicación conserva su ejecutable y su carpeta de datos independiente.

### Tu biblioteca y tus proyectos

- **Biblioteca** (Ctrl+Shift+L) recupera el texto abierto, filtra favoritos y archivados e indica el recuento disponible. En **Dónde se guarda mi biblioteca** encontrarás la ruta del perfil.
- **Proyectos** (Ctrl+Shift+B) crea un libro con autor y meta. Si ya hay uno abierto, entra en **Mis proyectos**. Añade capítulos y pulsa el título de uno para empezar. Al cerrar normalmente, CrabWriter recuerda el último documento, el capítulo y el cursor.
- **Guardar como .cw** (Ctrl+Shift+U) convierte el texto abierto en un proyecto nuevo de un capítulo. **Guardar copia .cw** en Proyectos guarda todo el libro en otro archivo, incluidos los libros anteriores con manifiesto TOML. La copia no incluye tu historial ni tus preferencias.
- **Estadísticas** (Ctrl+Shift+J) muestra el ritmo de escritura. Pulsa una barra para consultar ese día en **Calendario** (Ctrl+Shift+G). **Análisis** (Ctrl+Shift+I) calcula la extensión del texto actual, el tiempo de lectura, la longitud de las oraciones y las frecuencias.

En una instalación personal de Windows, los proyectos nuevos se guardan en `DatosCrabWriter/books` junto al ejecutable. Si la carpeta está protegida, se usa el perfil de usuario. Consulta [ubicaciones y migración](docs/STORAGE.md) antes de actualizar. La aplicación guarda automáticamente en el archivo abierto, incluidos los .cw externos.

### Ventana y progreso

En Windows arrastra el espacio vacío de la cabecera para mover la ventana. Un doble clic alterna maximizar y restaurar. El botón de cierre espera al guardado. Para mantener el marco de Windows inicia con `crabwriter.exe --marco-del-sistema`. Linux y macOS usan los controles de su escritorio. En Apariencia puedes ocultar la cabecera al concentrarte y recuperarla con Tab o al acercar el puntero arriba.

En Calendario selecciona Todo para ajustar las metas diaria y semanal. Puedes filtrar por documento, por proyecto abierto y por día.

### Primeros pasos

- Ejecuta `crabwriter.exe` desde el ZIP extraído o compila con `cargo run --release --locked`. Se necesitan Rust 1.96.0 y un enlazador nativo para compilar. Windows necesita el SDK con rc.exe. La aplicación funciona sin cuenta y sin red.
- Ctrl+N crea un borrador local. Ctrl+O abre proyectos .cw, Markdown o TXT UTF-8. **Se autoguarda en el archivo abierto**, incluso en TXT. Si deseas mantener un original intacto, usa Ctrl+Shift+S al abrirlo y elige un nombre nuevo antes de editar. Ctrl+S fuerza el guardado. Consulta las [garantías y límites](docs/STORAGE.md).
- Ctrl+F busca texto literal y Ctrl+H abre el reemplazo por coincidencia. Selecciona texto para mostrar la barra flotante. Usa Aa en la cabecera o Ctrl+Shift+K para fijar y ocultar la barra. Ctrl+B, Ctrl+I y Ctrl+Shift+X alternan negrita, cursiva y tachado. Ctrl+1 a Ctrl+3 aplican encabezados y Ctrl+7 y Ctrl+8 alternan listas numeradas y con viñetas. Ctrl+Z y Ctrl+Y deshacen y rehacen. Ctrl+Shift+P filtra los comandos. En macOS se usa Command.
- Ctrl+Shift+M oculta los controles, Ctrl+Shift+F atenúa el entorno, Ctrl+Shift+T centra el cursor y F11 alterna pantalla completa. Esc sale de los modos. En Escritura encontrarás lectura y borrador. Apariencia ajusta la fuente, el tamaño, el ancho de columna, el interlineado y el foco.
- Ctrl+Shift+Enter configura un compromiso. **F12 termina la sesión de inmediato dentro de la aplicación.** Lee [el alcance y las salidas](docs/COMMITMENT_MODE.md) antes de probarlo.
- Ctrl+Shift+L abre la biblioteca. Ctrl+Shift+B crea un libro y organiza capítulos. Usa Organizar para cambiar el orden o seleccionar capítulos. En Exportar proyecto, una selección vacía incluye el libro completo. Usa Ctrl+Shift+G para consultar el calendario.
- Ctrl+Shift+I analiza el cuerpo, permite guardar vocabulario e importar tu propia lista de palabras. La variante inicial de la interfaz es español de México. No se distribuye un diccionario comercial.

### Exportar

DOCX, EPUB, PDF y Typst interpretan las marcas de la barra de formato en cada párrafo y el separador de escena `***`. Al exportar un proyecto, DOCX y EPUB llevan el título y la autoría del libro. Las listas de DOCX usan prefijos de texto. Markdown y TXT conservan las marcas. Consulta el [alcance del formato](docs/adr/0017-manuscrito-y-exportacion.md).

En la biblioteca, «Buscar dentro de todos los textos» muestra hasta 200 coincidencias. Al elegir una del cuerpo, el editor la selecciona si el documento sigue igual. En libros .cw aparece un aviso cuando queda menos de 1 MiB de los 16 MiB disponibles. Si se rebasa el límite, usa **Guardar como** para conservar el capítulo por separado.

El PDF requiere el ejecutable opcional de Typst en una ruta absoluta de PATH. Se probó con 0.15.1. El archivo .typ se puede editar independientemente. Para compilarlo por tu cuenta instala Lora o pasa `--font-path assets/fonts`. Los destinos deben ser nuevos.

</details>

## Para contribuir

Consulta la [guía de desarrollo](CONTRIBUTING.md), la [arquitectura](docs/ARCHITECTURE.md) y las [pruebas realizadas](docs/VALIDATION.md). Para compilar desde el código fuente con Rust 1.96.0 ejecuta `cargo run --release --locked`.

[Plan de mejoras](docs/ROADMAP.md) · [Privacidad](docs/PRIVACY.md) · [Seguridad](SECURITY.md) · [Licencia](LICENSE) · [Guía de instalación](installer/NOTAS.md)

CrabWriter · M. H. Alberto
