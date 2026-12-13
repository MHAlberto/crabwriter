<img src="assets/brand/icon.png" width="110" alt="Cangrejo escritor">

# CrabWriter

[Página web](https://mhalberto.github.io/crabwriter/) · [Descargas y SHA-256](https://github.com/MHAlberto/crabwriter/releases) · [Guía de instalación](https://github.com/MHAlberto/crabwriter/blob/main/installer/NOTAS.md)

**El oficio de escribir.** · M. H. Alberto

Editor nativo local para Windows, Linux y macOS en desarrollo, versión local 0.2.0-dev. Se abre sobre una hoja en blanco o en el último texto. Escribe en el cuerpo o pulsa el título. El menú se abre arriba a la izquierda o con Ctrl+M. El contador a la derecha del título mide el cuerpo. Pasa el puntero sobre la cifra para localizar el archivo o pulsa para consultar el calendario.

**Perfil de desarrollo.** Esta compilación migra el perfil local al esquema 6 al abrirlo. Antes de actualizar la base de datos se crea una copia en backups/. El ejecutable anterior no reconoce esa versión. Si quieres poder volver atrás, conserva una copia del perfil con CrabWriter cerrado. Los archivos .md y .txt se mantienen en su ubicación. Los proyectos nuevos usan .cw.

## Qué puedes hacer desde el menú

- **Archivo** incluye Primeros pasos. Para proteger un proyecto abre Copias de proyecto con contraseña. Crea un archivo nuevo .cw.age con una contraseña de 12 caracteres o más. Descifrar requiere la contraseña y un destino .cw nuevo. **El original, las notas, el perfil y los respaldos automáticos permanecen sin cifrar.**
- **Revisiones** muestra las diferencias antes de restaurar y permite exportar la versión elegida en Markdown. Para guardar otra copia al trabajar, elige una carpeta fuera del perfil. Los respaldos de sesiones anteriores se conservan.
- **Biblioteca** busca dentro de los textos y capítulos registrados. Organiza entradas con carpetas, colecciones y etiquetas. La papelera es reversible y deja los archivos en su ubicación.
- **Proyectos** permite elegir una portada local, arrastrar capítulos al organizarlos, guardar fichas y ordenar sucesos por fecha. En Plan de escritura y entrega selecciona los días, la fecha límite y el total de palabras. Calendario calcula lo que falta hoy. El proyecto pasa al formato .cw 2 al guardar fichas o un plan.
- **Escritura** incluye notas al margen (Ctrl+Shift+C), lectura en voz alta (Ctrl+Shift+Q), temporizador de escritura y descanso, lluvia y mar. Las notas guardadas se quedan en el perfil. El lector utiliza la voz del sistema. En Linux se requieren espeak-ng para voz y aplay para ambiente.
- **Apariencia** permite cambiar el margen, el papel y las guías de página. Los folios son una referencia visual. Para el PDF y la fuente Typst puedes ajustar tamaño, margen, cuerpo de letra y portadilla en Exportar.
- **Análisis** propone correcciones puntuales de concordancia, repetición y puntuación, y estima cuántas palabras están en diálogo. El glosario de clic derecho incluye 28 entradas propias. **Estadísticas** incluye un mapa anual y agrupa palabras por la hora de inicio de cada sesión que dispone de ese dato.
- **Actualizar** permite buscar un instalador anterior. Conserva un perfil compatible para usarlo. Reinstalar el ejecutable no revierte los datos.

[Plan de proyecto](docs/screenshots/plan.png) · [Notas](docs/screenshots/notas.png) · [Comparar revisiones](docs/screenshots/revision-comparada.png) · [Calendario de entrega](docs/screenshots/entrega.png)

## Menú único y ortografía

Pulsa **Ctrl+M** para ver las doce secciones. En una ventana estrecha se eligen en el desplegable superior. Usa **Esc** o **Volver al texto** para retomar la edición.

En **Ortografía** (Ctrl+Shift+O) puedes aplicar una sugerencia, ir al texto, omitir una palabra o añadirla a tu vocabulario. Haz clic derecho sobre la línea ondulada roja para corregir la palabra sin salir de la hoja. Ctrl+Z deshace la sustitución en la hoja. El [diccionario de español de México](https://github.com/wooorm/dictionaries/tree/8cfea406b505e4d7df52d5a19bce525df98c54ab/dictionaries/es-MX) funciona sin conexión. El subrayado cubre el cuerpo completo y las sugerencias se calculan en grupos de 32. En el panel usa F7 y Mayús+F7 para recorrer las apariciones y abre Omisiones temporales para reincorporar palabras. Puede haber nombres propios válidos entre los resultados.

En **Escritura → Cuándo revisar** elige cuándo ver las marcas. Por defecto aparecen tras una pausa y se ocultan en concentración hasta volver a la escritura normal. También puedes mantenerlas durante la concentración o revisar únicamente al abrir Ortografía. La preferencia se guarda con la vista del documento.

[Menú](docs/screenshots/menu.png) · [Ortografía](docs/screenshots/ortografia.png) · [Actualizar](docs/screenshots/actualizar.png)

## Actualizar desde la aplicación

Abre **Actualizar → Buscar actualizaciones** (Ctrl+Shift+Y abre la sección). Solo al solicitarlo, la app consulta las publicaciones oficiales de GitHub mediante curl del sistema. Una versión de desarrollo admite preliminares. Si hay una publicación posterior, elige **Descargar y verificar** y luego **Guardar, cerrar e instalar**. El instalador permanece en Descargas. Si falla el guardado, resuelve el conflicto antes de volver a intentarlo. En Windows la instalación es por usuario. Una copia portátil en otra ubicación conserva su ejecutable y su carpeta de datos independiente.

![Corrección en la hoja](docs/screenshots/corregir-en-texto.png)

## Tu biblioteca y tus proyectos

- **Biblioteca** (Ctrl+Shift+L) recupera el texto abierto, filtra favoritos y archivados e indica el recuento disponible. En **Dónde se guarda mi biblioteca** encontrarás la ruta del perfil.
- **Proyectos** (Ctrl+Shift+B) crea un libro con autor y meta. Si ya hay uno abierto, entra en **Mis proyectos**. Añade capítulos y pulsa el título de uno para empezar. Al cerrar normalmente, CrabWriter recuerda el último documento, el capítulo y el cursor.
- **Guardar como .cw** (Ctrl+Shift+U) convierte el texto abierto en un proyecto nuevo de un capítulo. **Guardar copia .cw** en Proyectos guarda todo el libro en otro archivo, incluidos los libros anteriores con manifiesto TOML. La copia no incluye tu historial ni tus preferencias.
- **Estadísticas** (Ctrl+Shift+J) muestra el ritmo de escritura. Pulsa una barra para consultar ese día en **Calendario** (Ctrl+Shift+G). **Análisis** (Ctrl+Shift+I) calcula la extensión del texto actual, el tiempo de lectura, la longitud de las oraciones y las frecuencias.

En una instalación personal de Windows, los proyectos nuevos se guardan en `DatosCrabWriter/books` junto al ejecutable. Si la carpeta está protegida, se usa el perfil de usuario. Consulta [ubicaciones y migración](docs/STORAGE.md) antes de actualizar. La aplicación guarda automáticamente en el archivo abierto, incluidos los .cw externos.

[Ver biblioteca](docs/screenshots/biblioteca.png) · [Proyecto](docs/screenshots/proyecto.png) · [Estadísticas](docs/screenshots/estadisticas.png) · [Calendario](docs/screenshots/calendario.png) · [Análisis](docs/screenshots/analisis.png) · [Plantilla .cw](examples/Mi%20primer%20libro.cw)

## Ventana y progreso

En Windows arrastra el espacio vacío de la cabecera para mover la ventana. Un doble clic alterna maximizar y restaurar. El botón de cierre espera al guardado. Para mantener el marco de Windows inicia con `crabwriter.exe --marco-del-sistema`. Linux y macOS usan los controles de su escritorio. En Apariencia puedes ocultar la cabecera al concentrarte y recuperarla con Tab o al acercar el puntero arriba.

En Calendario selecciona Todo para ajustar las metas diaria y semanal. Puedes filtrar por documento, por proyecto abierto y por día.

## Primeros pasos

- Ejecuta `crabwriter.exe` desde el ZIP extraído o compila con `cargo run --release --locked`. Se necesitan Rust 1.96.0 y un enlazador nativo para compilar. Windows necesita el SDK con rc.exe. La aplicación funciona sin cuenta y sin red.
- Ctrl+N crea un borrador local. Ctrl+O abre proyectos .cw, Markdown o TXT UTF-8. **Se autoguarda en el archivo abierto**, incluso en TXT. Si deseas mantener un original intacto, usa Ctrl+Shift+S al abrirlo y elige un nombre nuevo antes de editar. Ctrl+S fuerza el guardado. Consulta las [garantías y límites](docs/STORAGE.md).
- Ctrl+F busca texto literal y Ctrl+H abre el reemplazo por coincidencia. Selecciona texto para mostrar la barra flotante. Usa Aa en la cabecera o Ctrl+Shift+K para fijar y ocultar la barra. Ctrl+B, Ctrl+I y Ctrl+Shift+X alternan negrita, cursiva y tachado. Ctrl+1 a Ctrl+3 aplican encabezados y Ctrl+7 y Ctrl+8 alternan listas numeradas y con viñetas. Ctrl+Z y Ctrl+Y deshacen y rehacen. Ctrl+Shift+P filtra los comandos. En macOS se usa Command.
- Ctrl+Shift+M oculta los controles, Ctrl+Shift+F atenúa el entorno, Ctrl+Shift+T centra el cursor y F11 alterna pantalla completa. Esc sale de los modos. En Escritura encontrarás lectura y borrador. Apariencia ajusta la fuente, el tamaño, el ancho de columna, el interlineado y el foco.
- Ctrl+Shift+Enter configura un compromiso. **F12 termina la sesión de inmediato dentro de la aplicación.** Lee [el alcance y las salidas](docs/COMMITMENT_MODE.md) antes de probarlo.
- Ctrl+Shift+L abre la biblioteca. Ctrl+Shift+B crea un libro y organiza capítulos. Usa Organizar para cambiar el orden o seleccionar capítulos. En Exportar proyecto, una selección vacía incluye el libro completo. Usa Ctrl+Shift+G para consultar el calendario.
- Ctrl+Shift+I analiza el cuerpo, permite guardar vocabulario e importar tu propia lista de palabras. La variante inicial de la interfaz es español de México. No se distribuye un diccionario comercial.

## Exportar

Markdown conserva las marcas. TXT, EPUB y DOCX tienen una presentación básica que puede conservar símbolos Markdown. El PDF requiere el ejecutable opcional de Typst en una ruta absoluta de PATH. Se probó con 0.15.1. El archivo .typ se puede editar independientemente. Para compilarlo por tu cuenta instala Lora o pasa `--font-path assets/fonts`. Los destinos deben ser nuevos.

## Estado de la entrega

[Análisis de la cabecera](docs/CABECERA.md) · [Comparación visual con Poe](docs/POE_WRITER.md) · [Validación](docs/VALIDATION.md) · [Arquitectura](docs/ARCHITECTURE.md) · [Plan y límites](docs/ROADMAP.md) · [Desarrollo](CONTRIBUTING.md) · [Privacidad](docs/PRIVACY.md)

Esta versión preliminar carece de firma de distribución y notarización. Conserva copias independientes de manuscritos importantes. Las fuentes incluidas se distribuyen con sus licencias OFL. La licencia de distribución del código propio queda a decisión del titular.
