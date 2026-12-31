# Validación

## 0.4.2 · Diálogo en el cursor

En Windows pasaron 110 pruebas del espacio de trabajo y cinco opcionales (tres de Typst, manuscritos extensos y descarga verificada del instalador estable). Clippy pasó con todas las características. En un perfil temporal, las pruebas simulan Ctrl+Mayús+2 y Ctrl+Mayús+4 entre texto con un acento descompuesto, un emoji y un sufijo. Verifican la selección, la escritura posterior, el texto intacto a ambos lados y el regreso al original con deshacer. También cubren una línea vacía, sangría, guiones iniciales y una segunda raya dentro del mismo párrafo.

El recorrido visual de 95 capturas usa un perfil temporal en Windows. En Escritura, la sección Diálogo y puntuación en español muestra los atajos y la explicación actualizada. La validación automatizada en Linux y macOS se ejecuta en GitHub Actions. La inspección visual en esos dos sistemas queda pendiente.

## 0.4.1 · Diálogos

En Windows pasaron 108 pruebas de `cargo xtask verify`, las cinco opcionales (tres de Typst, manuscritos extensos y descarga del instalador estable con verificación de huella) y Clippy con todas las características. Se generaron 95 capturas con un perfil temporal. La revisión visual de Exportar confirmó que la página ajustada cabe a 430 × 640. Al 150 % en 1080 × 800, se requiere desplazamiento para ver la parte inferior de la vista previa. El título y el cierre permanecen visibles.

La prueba `cancel_export_keeps_selection_and_returns_to_project` usa un proyecto temporal de dos capítulos. Simula clics sobre las seis etiquetas de formato, comprueba que cambiar de formato no inicia la exportación y pulsa Esc. Verifica el regreso a Proyectos y la conservación del segundo capítulo y del formato DOCX.

El recorrido visual añade cinco capturas al final de la secuencia de 0.4.0. Revisar en `artifacts` la selección parcial en `exportar-proyecto.png`, el modo oscuro en `exportar-compacto.png`, la escala del 150 % en `exportar-ampliado.png`, la búsqueda en `buscar-compacto.png` y el filtro en `atajos-filtrados.png`. En `previa-pdf.png` comprobar que se distingue la página completa. La prueba automatizada de contraste detecta capturas vacías, pero no detecta controles cortados.

Se comprueba en egui que el selector de cada una de las doce secciones permanece dentro de la pantalla a 430 × 640 y 720 × 533. Enter y Mayús + Enter recorren acentos equivalentes sin modificar el original. Esc cancela la captura de un atajo sin cerrar el panel.

Queda pendiente recorrer el selector de archivos nativo al guardar y cancelar en cada sistema y repetir la inspección visual en Linux y macOS.

## 0.4.0 · manuscrito y exportación

En Windows, `cargo xtask verify` completó 104 pruebas, la compilación de distribución y la documentación. También pasó Clippy con todas las características. Los perfiles temporales cubren permisos, recuperación, conflictos, reinicio tras borrar el título, búsquedas con caracteres descompuestos, sustitución de una selección por una imagen y reordenamiento de escenas con deshacer. Se probó un .cw con 9 MiB en un capítulo y un intento de guardar otros 7 MiB en el segundo. Se comprobaron el original intacto, el borrador de recuperación y el guardado del segundo capítulo en Markdown.

Se verificaron la migración desde el esquema 8 con una nota antigua, la persistencia de respuestas y decisiones, el aislamiento entre documentos y la asociación de fichas al reordenar escenas. Un DOCX comprimido sintético con inserciones y eliminaciones se abrió sin alterar el original. La prueba de reemplazo por libro excluyó una coincidencia y comprobó la copia anterior, deshacer, la interrupción por falta de espacio simulada y el rechazo de cambios externos. La medición opcional del búfer en modo release abrió 100 000 y 500 000 palabras en aproximadamente 5 y 25 ms respectivamente. No incluye el tiempo de presentar el documento en la ventana.

Las tres pruebas opcionales de `cargo test -p crabwriter-runtime --locked typst_ -- --ignored` pasaron. Para conservar las muestras, establece `CRABWRITER_SAMPLE_DIR` en un directorio vacío con ruta absoluta antes de ejecutar las pruebas. Se crean libro.docx, libro.epub y libro.pdf sin sobrescribir archivos.

- **EPUB**. El libro sintético de 20 capítulos pasó EPUBCheck 5.4.0 sin errores ni advertencias. Se revisaron el XML, el índice y los metadatos.
- **DOCX**. Se comprobó el XML de los componentes. La lectura independiente mediante python-docx confirmó 20 encabezados de primer nivel, una imagen y los datos del libro. Las pruebas de Rust verifican los estilos y las marcas de texto.
- **PDF**. El archivo contiene 22 páginas con portadilla e índice. Se inspeccionaron el texto extraído, los metadatos, las fuentes y una muestra de páginas renderizadas. Se comprobó la cursiva de Libertinus Serif, la negrita, el tachado, las listas y la imagen sintética.
- **Interfaz**. El recorrido `cargo run --features visual-smoke -- --visual-smoke` generó 90 capturas. Se inspeccionaron los resultados resaltados, la selección en la hoja, el aviso con 512 KiB disponibles simulados, el tablero, los comentarios, los reemplazos, el informe de importación y la página de Typst. Se ajustó la ventana de exportación y se sustituyeron símbolos sin glifo por texto legible. El recorrido usa un perfil temporal y requiere Typst en PATH.

Quedan pendientes la revisión visual en Word, LibreOffice y lectores EPUB, y el recorrido de esta versión en Linux y macOS.

## 0.3.6 · edición y recuperación

En Windows se completaron `cargo xtask verify` con 88 pruebas, Clippy con todas las características y las dos exportaciones opcionales con Typst. Se usaron perfiles temporales. Hay pruebas de migración desde esquema 7, secuencias repetidas y tardías, disco lleno simulado durante el reemplazo, recuperación tras reiniciar, permisos de solo lectura, autoguardado con trabajo pendiente, alternancia entre informes, CSV, sprints, Esc, diálogo, comparación entre dos guardados, texto descompuesto, rotación protegida y lectura del libro tras editar.

El recorrido con `cargo run --features visual-smoke -- --visual-smoke` generó 80 capturas. La comprobación automática de dimensiones y contraste descarta capturas vacías. La inspección manual por muestreo incluyó la comparación en columnas, la lectura continua, el historial del libro, los modos a ciegas y sprint, el reloj, Proyectos, Estadísticas y Ortografía. El máximo observado de memoria residente del proceso de depuración durante el recorrido fue 112 MiB. Faltan mediciones de batería en hardware real, lectores de pantalla y revisión visual en escritorios físicos de Linux y macOS.

Con `cargo test --release -p crabwriter-editor long_manuscripts -- --ignored --nocapture`, una ejecución local midió 5.7 y 28.7 ms para abrir 100 000 y 500 000 palabras sintéticas. Diez inserciones al final con su deshacer tomaron 0.57 y 1.64 ms en total, respectivamente. Estas cifras corresponden al búfer, sin composición tipográfica, ortografía ni guardado. No se usan como umbrales de aprobación.

## 0.3.5 · tiempo e historial

En Windows se ejecutaron cargo xtask verify, Clippy con todas las características y las dos pruebas de Typst. Las pruebas de reloj simulan el límite de inactividad, cambio de documento, pausa, pérdida del foco, suma de tramos, reinicio de la sesión y reapertura del libro. La sesión informativa se reinicia al abrir la aplicación y las estadísticas leen los registros previos. Se verificó el atajo Ctrl+T con un perfil temporal y con una asignación existente. Las pruebas de resumen incluyen una semana entre dos años y registros duplicados.

Las pruebas de revisiones cubren el guardado manual sin reemplazar el archivo, la rotación de 31 guardados automáticos, cambios con caracteres descompuestos y la llegada de una comparación tras editar. El recorrido visual de 74 estados incluye los temas claro y oscuro, el Pomodoro en pausa a 430 puntos, la comparación por palabras y líneas y el tiempo por capítulo. Los tiempos de ejemplo se simularon sin documentos personales.

Las comprobaciones locales incluyen conflicto en disco, archivo de solo lectura y reinicio en perfil temporal. Queda pendiente la inspección visual en escritorios físicos de macOS y Linux.

## 0.3.0 · edición y revisión

En Windows se ejecutaron cargo xtask verify, Clippy con todas las características y las pruebas opcionales de Typst 0.15.1. La prueba de PDF con ilustración comprueba la presencia de un recurso de imagen. Para DOCX y EPUB se abrieron los contenedores y se cotejaron los bytes del PNG y el escape de la descripción. Se probó la migración desde el esquema 6 con copia anterior, cambio del espaciado y reapertura.

El recorrido nativo con perfil temporal incluyó las tres vistas renovadas en modo oscuro, la hoja con una imagen de prueba, la corrección en dos colores y ventanas estrechas. Se revisaron el espaciado, la ubicación de la acción de inicio y los límites de los controles. La simulación de entrada comprueba el pegado de texto y el rechazo de las imágenes tardías. Para las imágenes se inyectaron píxeles de prueba, sin tocar el portapapeles personal.

La comprobación automática de macOS corre en Intel y verifica también el destino aarch64-apple-darwin. Para probar en hardware Apple Silicon selecciona la opción de ejecución nativa en el flujo Validación. Es una comprobación complementaria a la del instalador universal. La prueba de atajos libera las texturas del fotograma simulado aunque no haya un renderizador.

Quedan pendientes la prueba física del portapapeles en cada escritorio y la lectura de los paquetes de oficina con aplicaciones externas. Consulta el [análisis comparativo](ESCRITURA-03.md).

## 0.2.0 · diálogo y puntuación

GitHub Actions publicó los paquetes de Windows, Ubuntu y macOS universal como [v0.2.0](https://github.com/MHAlberto/crabwriter/releases/tag/v0.2.0). Las diez descargas coincidieron con la lista de huellas SHA-256 y con las huellas de GitHub. El ejecutor macOS Intel compiló y verificó el binario universal.

En Windows se ejecutaron cargo xtask verify y las pruebas opcionales, incluida la exportación real con Typst. La prueba de diálogo simula un atajo con tecla física, convierte el guion inicial, añade comillas españolas sobre una selección que contiene Unicode descompuesto, verifica deshacer y comprueba dónde queda el cursor al insertar ¿?.

El recorrido nativo se ejecutó con un perfil temporal y documentos de ejemplo. Se inspeccionaron el [menú Escritura](screenshots/escritura.png) y la barra de formato. La validación física de distribuciones de teclado y las pruebas prolongadas de diálogos siguen en el plan de mejoras.

## 0.2.0-dev · publicación para Windows, Linux y macOS

El 13 de diciembre se publicó [v0.2.0-dev](https://github.com/MHAlberto/crabwriter/releases/tag/v0.2.0-dev) desde el commit `dbef2aa`. Pasaron la [validación en tres sistemas](https://github.com/MHAlberto/crabwriter/actions/runs/49116754034), el [empaquetado y la auditoría](https://github.com/MHAlberto/crabwriter/actions/runs/49116774442) y la [publicación de la web](https://github.com/MHAlberto/crabwriter/actions/runs/49117571917). Tras el aviso de la primera auditoría se actualizó age a 0.13.0 y curve25519-dalek a 5.1.0.

Se descargaron los diez paquetes y se cotejó cada uno con SHA256SUMS.txt y con la huella de la API de GitHub. La prueba de integración del actualizador, ejecutada por separado con CRABWRITER_TEST_GITHUB habilitado en Windows, encontró y verificó el instalador 0.2.0-dev en una carpeta temporal. Confirmó que la misma versión no se ofrece como actualización. Se conservan las publicaciones anteriores.

Se comprobaron los 20 archivos de la [galería](GALERIA.md) contra los objetos de GitHub y se inspeccionaron en el navegador la portada y la galería. El recorrido de la web se probó a 1280 y 390 píxeles. La página pública respondió con doce vistas y los once enlaces de descarga esperados, incluida la lista de huellas.

### Pruebas locales en Windows x64

**Pruebas automatizadas.** cargo xtask verify comprobó formato, Clippy, 59 pruebas ordinarias, compilación de entrega y documentación. Se ejecutó Clippy también con todas las características. La suite con --include-ignored verificó además el PDF real de Typst. El caso opcional de GitHub regresa sin efectuar solicitudes cuando falta CRABWRITER_TEST_GITHUB. La prueba de red se hizo por separado tras publicar.

Se probaron el respaldo previo del esquema 5, las notas por documento, la papelera reversible, la búsqueda en capítulos sin abrir, un original de solo lectura, la carpeta de respaldo sin permisos, copia externa modificada por terceros y portadas. El descifrado con una clave errónea no creó el destino. El proyecto descifrado con la clave correcta conservó sus fichas. Se verificaron plazos inclusivos con días de descanso, pausa y restauración del foco, Unicode descompuesto, mil marcas y sugerencias del segundo grupo.

**Inspección visual.** Se generaron 56 capturas con visual-smoke en un perfil temporal. Se revisaron, entre otras, [guía estrecha](screenshots/guia.png), [notas](screenshots/notas.png), [notas en ventana estrecha](screenshots/notas-compactas.png), [plan](screenshots/plan.png), [calendario](screenshots/entrega.png), [comparación](screenshots/revision-comparada.png), [escritura](screenshots/escritura.png) y ortografía. Se corrigió la superposición de la barra de formato al tomar notas y se centró la guía en una ventana modal. El recorrido deja estabilizar la animación antes de tomar cada captura.

**Instalación.** Se generaron el binario, el instalador NSIS y el ZIP. Se verificaron los SHA-256 de ambos paquetes y la igualdad del ejecutable extraído con el de distribución. La instalación silenciosa, apertura de la copia de ejemplo, cierre, reinstalación en la misma ruta, reinicio usando DatosCrabWriter junto al ejecutable y desinstalación conservaron el perfil de prueba y los bytes del proyecto. Esta prueba se realizó en una carpeta aislada sin registrar asociaciones de archivos del usuario.

**Pendiente.** Prueba auditiva de las voces y ambientes en equipos finales, registro de asociaciones en el instalador interactivo, instalación interactiva de una actualización desde esta compilación, pruebas de larga duración, cuota global de respaldos, firma, notarización y pruebas de escritorio en equipos físicos con Linux y macOS. Los resultados de las versiones anteriores que siguen son históricos.

## 0.1.2-dev · menú, ortografía y actualizaciones

- **Pruebas locales en Windows x64.** Se ejecutaron cargo xtask verify, Clippy con todas las características y la suite con pruebas opcionales. Pasaron 51 pruebas ordinarias y la compilación real con Typst. También se ejecutó por separado la prueba de integración con CRABWRITER_TEST_GITHUB habilitado. Consultó la API y verificó en una carpeta temporal los instaladores de 0.1.0-dev y, tras publicar, 0.1.2-dev. Comprobó tamaño y SHA-256 sin lanzarla.
- **Editor y datos.** La prueba de puntero abre las alternativas con el botón secundario y corrige en la hoja. Se comprobó Deshacer, modo lectura, pausa al concentrarse, reactivación al salir, omisiones del diccionario personal al reiniciar, rangos con Unicode descompuesto y respaldo previo del esquema 4. La prueba de biblioteca trasladada usa una ruta con un alias y conserva la identidad del capítulo. Las pruebas de actualización rechazan borradores, descargas manipuladas y destinos distintos, y cancelan la intención de instalar ante un fallo de guardado.
- **Recorrido visual.** Se generaron 44 capturas nativas con datos de prueba. Se inspeccionaron el menú, Escritura, Biblioteca, el selector compacto, las sugerencias en el texto, las marcas rojas en ambos temas, la concentración sin marcas y Actualizar. Playwright verificó la portada y la galería a 1440 y 390 píxeles de ancho.
- **Instalador.** Se compararon el ejecutable del ZIP y el del instalador NSIS. En una carpeta temporal se abrió una copia .cw con espacios en la ruta, se cerró normalmente y se inició de nuevo sin argumentos. La desinstalación silenciosa conservó la base del perfil. También se probó la actualización silenciosa de 0.1.1-dev a 0.1.2-dev en la misma ruta. Antes de iniciar el programa se comparó la huella de la base. El inicio migró el perfil del esquema 4 al 5, con una sola copia previa, y un tercer ciclo cerró sin errores. Faltan una prueba guiada completa en cada sistema, firma de distribución y notarización.
- **Publicación.** La primera validación reveló una diferencia de compilación en sistemas Unix y la prueba de traslado detectó rutas equivalentes representadas de forma distinta en Windows y macOS. Tras resolverlas se completaron [validación](https://github.com/MHAlberto/crabwriter/actions/runs/49051838186), [paquetes y auditoría](https://github.com/MHAlberto/crabwriter/actions/runs/49051837323) y [despliegue de Pages](https://github.com/MHAlberto/crabwriter/actions/runs/49052144784). Se descargaron los diez archivos de la [versión preliminar](https://github.com/MHAlberto/crabwriter/releases/tag/v0.1.2-dev) y se cotejaron sus tamaños y huellas con GitHub y SHA256SUMS.txt.
- **Página pública.** Los once enlaces de descarga coinciden con los activos publicados. Se compararon por huella la página, sus estilos y cuatro capturas. Se inspeccionaron las descargas públicas en Chrome a 1366 y 390 píxeles de ancho.

## 0.1.1-dev · biblioteca y proyectos .cw

**Windows x64 local.** Pasaron cargo xtask verify con 42 pruebas ordinarias, Clippy con todas las características y la ejecución con --include-ignored con 43 pruebas en total, incluido Typst. Se generaron 36 capturas con perfil aislado. Los archivos de esta versión se quedan en dist/. Las acciones públicas citadas más abajo corresponden a 0.1.0-dev.

- **Guardado y continuidad.** Las pruebas abren una copia .cw en otro perfil, reordenan capítulos, preservan texto descompuesto, títulos y posiciones, rechazan formatos desconocidos y detectan cambios externos. Se conserva una recuperación tras conflicto. Un ensayo de interfaz guarda, cierra y reabre en el segundo capítulo con la misma identidad y cursor antes de recorrer las cinco vistas. Los ensayos con 100 capítulos en archivos individuales siguen cubriendo el formato TOML anterior.
- **Migración.** Se simuló un perfil de esquema 3 sin campos nuevos. El bloqueo impidió copiarlo mientras estaba abierto. Una vez cerrado se comprobó la copia previa de redb, el mismo identificador y la independencia del original tras guardar en el perfil nuevo. Otra prueba movió la biblioteca de proyectos .cw a otra carpeta. Se mantienen pruebas de lectura, permisos y recuperación de los esquemas 0, 1 y 2.
- **Mediciones.** Se contrastaron recuentos de grafemas, texto sin espacios, párrafos, líneas, palabras de una aparición, oraciones y texto vacío. El resumen comprueba sesiones repetidas, documentos, duración activa máxima y pegado.
- **Inspección de la ventana.** [Biblioteca](screenshots/biblioteca.png), [creación de un libro](screenshots/libro.png), [capítulos](screenshots/proyecto.png), [estadísticas](screenshots/estadisticas.png), [calendario](screenshots/calendario.png), [análisis](screenshots/analisis.png), [ventana estrecha](screenshots/proyecto-compacto.png) y [tema oscuro](screenshots/proyecto-noche.png). Se corrigió el contraste de los botones principales y la disposición de las pestañas en ventanas estrechas.
- **Instalación.** Se comprobaron las huellas del instalador NSIS y del ZIP. Sus ejecutables coinciden. Se inició la aplicación instalada con una copia de la plantilla .cw en una ruta con espacios y un perfil temporal dentro de DatosCrabWriter. Se reinició sin argumento ni variable de perfil. Ambos cierres terminaron con código 0. La desinstalación silenciosa conservó la base de prueba.
- **Pendiente.** Asociación interactiva de extensiones, dispositivos físicos de Linux y macOS, pruebas prolongadas y firma de distribución. No se usaron manuscritos personales.

| Archivo local | SHA-256 |
| --- | --- |
| crabwriter.exe | `59335915c977ee70cbbf0f6d9dd363b27ec0d82059244f961413c346b03161e1` |
| CrabWriter-0.1.1-dev-windows-x86_64.zip | `496bc6a45e488b7097d9d250a15c9560db956cae89ec8f8413f867b4a08e6985` |
| CrabWriter-0.1.1-dev-windows-x86_64-setup.exe | `dc5bbeffc3ec7b2400a68638c9794faefb32345a83334468acf045e7af794ef5` |

# Historial de validación de 0.1.0-dev

Entorno local Windows x64, toolchain Rust 1.96.0 MSVC y Typst 0.15.1. Compilación 0.1.0-dev. Los números corresponden a esta entrega.

## Resultados

| Comprobación | Evidencia |
| --- | --- |
| cargo metadata --format-version 1 --locked --offline | Siete crates de producto y xtask. Grafo en ARCHITECTURE.md |
| cargo xtask verify | Formato, Clippy con -D warnings, 36 pruebas normales, release y documentación sin dependencias correctos |
| cargo clippy --workspace --all-features --all-targets --locked --offline -- -D warnings | Correcto también con recorrido gráfico |
| cargo test --workspace --offline --locked -- --include-ignored | 37 pruebas correctas, cero fallos, incluida compilación PDF real |
| cargo run --features visual-smoke --locked -- --visual-smoke | Ventana nativa con perfil temporal. 25 capturas en artifacts/ |
| cargo xtask installer | ZIP e instalador NSIS 3.12 creados, sumas SHA-256 comprobadas |

## Ventana, datos y volumen

- [Cabecera de 48 puntos](CABECERA.md). Pruebas de egui para botones con el menú abierto, arrastre, doble clic, edición, cierre con guardado y conflicto. Windows UI Automation cambió una ventana real de normal a maximizada, restaurada, minimizada y restaurada. Se leyó el estado del sistema en cada paso y se solicitó un cierre normal. La prueba de los gestos de ratón corresponde al contexto de egui.
- Migración de esquemas 0, 1 y 2. Se leyó por separado el catálogo de la copia anterior. Al retirar el destino de respaldo de la base 2, la apertura falló sin modificar la versión. Tras restaurarlo, se recuperaron el texto, el identificador y el cursor. Un archivo de sólo lectura rechazó la escritura y se guardó en otra ruta.
- Un libro temporal de 100 capítulos conservó el orden y la selección de exportación tras mover el último al principio. Cambiar el cuerpo por otro de igual tamaño invalidó su recuento. La prueba de medianoche separó la actividad normal. [Mediciones del motor](PERFORMANCE.md).
- Se repitió la suite de escritorio cinco veces después de esperar el cierre del trabajador antes de reabrir el perfil. La [validación de la compilación](https://github.com/MHAlberto/crabwriter/actions/runs/49021247257) cubre Windows, Ubuntu y macOS e incluye cargo-deny.
- Una prueba aleatoria de Linux encontró una resta incorrecta al borrar una marca alfabética unida a espacios de distintos orígenes. Se reprodujo en Windows con U+05BF y dos espacios. La corrección conserva el contexto de línea. Se ejecutó la prueba de regresión y se compararon los totales y la atribución con el cálculo completo tras editar, deshacer y rehacer en 8 192 secuencias aleatorias adicionales.

## Interfaz inspirada en Poe Writer

[Comparación y fuentes](POE_WRITER.md) · [Plan de mejoras](ROADMAP.md)

- Con eventos de puntero de egui se abrió el menú, se cerró con clic fuera, se fijó la barra, se aplicó negrita y se retiró desde la barra flotante. El contador abrió el calendario y Esc cerró Apariencia. Se comprobó febrero de 2024 con inicio en jueves y 29 días.
- El historial agrupó cambios de listas y encabezados sobre dos líneas con Unicode descompuesto. Se probó el tachado reversible y el bloqueo en lectura. La prueba de reinicio conservó tema, barra, tamaño, interlineado y ancho. La migración desde el esquema 1 leyó una vista anterior sin esos campos.
- Una primera captura mostró saturación de la cola al enviar tres altas de capítulos y consultas consecutivas. El recuento ahora espera a que la cola quede libre. La prueba de regresión verifica los tres capítulos. La prueba de almacenamiento distingue cero palabras de un capítulo ausente y excluye los títulos.
- Se repitió el recorrido gráfico con el control de errores activo. Se inspeccionaron la posición de las herramientas, el menú, la apariencia, el foco, la vista del proyecto de tres capítulos y el calendario de la sesión temporal. Los fotogramas de Poe proceden de vídeos públicos. La validación interactiva sólo corresponde a CrabWriter.

## Publicación de manuscritos

Se ejecutó el exportador de office.rs con dos capítulos de prueba y con un documento sin título. La primera comprobación de este último detectó un encabezado vacío. El índice y el encabezado ahora comparten el nombre «Capítulo 1» cuando falta el título o queda vacío tras filtrar caracteres inválidos. Una prueba cubre también el segundo capítulo. Ambos EPUB corregidos pasaron [EPUBCheck 5.4.0](https://github.com/w3c/epubcheck/releases/tag/v5.4.0) sin errores ni advertencias. Se comprobó la estructura XML del DOCX de dos capítulos. Queda la revisión visual en lectores y procesadores reales.

## Evidencia por área

- La prueba previa de TextEdit recibió «México, niño. ¡Sí!» y contó tres palabras. El widget completo se probó después con texto descompuesto, retroceso, confirmación IME simulada, pegado, historial, búsqueda, estilo, autoguardado y reapertura.
- proptest ejecutó secuencias aleatorias de inserción, sustitución y borrado. Se comparó el contador incremental con el cálculo completo y el estado tras deshacer y rehacer.
- Se probaron cambios durante un guardado, cierre normal y perfil reabierto. Se provocaron conflictos escribiendo desde fuera, eliminación del archivo, entrada inválida, pérdida de sesión con copia pendiente, apertura simultánea y migración desde esquema 0. Se recuperó el borrador en otro archivo.
- Se simuló una sesión de 1 000 palabras en un Context de egui, la exclusión de pegado, la salida F12 durante confirmación y el registro de dos resultados diferentes. El dominio incluye pruebas de tiempo vencido, interrupción, abandono y restauración. No se activó primer plano en el escritorio personal.
- Se verificaron orden e identidad de capítulos, selección de exportación y relectura de manifiesto. Se compararon TTR y MATTR, palabras personales, sugerencias, racha rota e idempotencia de sesiones. Se reabrieron DOCX y EPUB como archivos ZIP y se comprobó texto XML escapado. El motor Typst generó un PDF con cadenas que incluían comillas y llamadas a panic y read como contenido literal.
- Se inspeccionó la ventana en blanco, claro, oscuro, minimalista, foco con máquina de escribir, menú, configuración del compromiso, biblioteca, manuscritos, progreso, zoom 150 %, Markdown y cuerpo de 10 000 palabras. Se corrigieron divisores, transiciones y altura del diálogo. Para repetir, usa los comandos de CONTRIBUTING.md.
- Se extrajo el ZIP y se ejecutó el instalador en modo silencioso en una ruta única de artifacts/, sin crear acceso directo personal. El contenido de ambos incluyó binario, README, licencias de las cuatro fuentes e inventario de dependencias. El instalador también produjo Uninstall.exe. La desinstalación silenciosa retiró el ejecutable y conservó la base del perfil de prueba. Los dos ejecutables de la aplicación coincidieron por SHA-256 con el binario release.

El ejecutable release de dist/ también arrancó con un perfil nuevo en artifacts/. Se comprobó la ventana CrabWriter, la creación de activity.redb, profile.lock y un Markdown vacío y la salida 0 tras solicitar un cierre normal al gestor de ventanas.

Se conservó el texto original de los avisos OFL, incluido el espacio final en la línea 21 de cada archivo.

## Distribución pública

La [publicación desde Actions](https://github.com/MHAlberto/crabwriter/actions/runs/49021250555) produjo [v0.1.0-dev](https://github.com/MHAlberto/crabwriter/releases/tag/v0.1.0-dev) desde cba2528. Se descargaron los diez archivos y todos coincidieron con SHA256SUMS.txt.

- **Windows x64.** Se verificaron el ejecutable independiente, el portátil y la instalación silenciosa publicada. Se abrió la copia instalada con un perfil temporal, se probaron los cambios de estado de ventana y se desinstaló sin perder el perfil. El descargador obtuvo el mismo instalador. Se comprobó que el icono de 32 × 32 incluye rojo en la aplicación y el instalador.
- **Ubuntu 24.04 x64.** El flujo instaló el DEB en el agente y comparó el binario con el original. El ZIP y el descargador se verificaron por huella.
- **macOS.** Se verificaron las arquitecturas arm64 y x86_64 del programa y del descargador, la firma ad hoc de la aplicación, el contenido del PKG y la integridad de la imagen DMG. Estas comprobaciones no sustituyen una prueba de instalación interactiva ni la notarización.
- **Web.** Tras el [despliegue](https://github.com/MHAlberto/crabwriter/actions/runs/49022114706) se comprobó que [GitHub Pages](https://mhalberto.github.io/crabwriter/) responde con HTTP 200 y contiene las once direcciones de descarga de GitHub y diez tamaños. Se revisó en Chrome a 1366 × 870 y 390 × 844. La generación del sitio rechazó un conjunto incompleto de archivos.

## Artefactos locales

Estas huellas corresponden a la compilación local de Windows. Para verificar los archivos de GitHub usa el archivo SHA256SUMS.txt de la [versión descargada](https://github.com/MHAlberto/crabwriter/releases).

| Archivo | SHA-256 |
| --- | --- |
| crabwriter.exe | `40113202e00573004d95b3d1158bafaed437a5451bc9408142b3589758f4483c` |
| CrabWriter-0.1.0-dev-windows-x86_64.zip | `32ea534ede2a233458cae388679ebbc2fa0e25474637d077f23c8ba9909eee9e` |
| CrabWriter-0.1.0-dev-windows-x86_64-setup.exe | `32bf15881d5989a2ba80b7be85f7b46453032bb869571ffd64d330269e453f32` |

NSIS provino del [archivo de MacPorts](https://distfiles.macports.org/nsis/nsis-3.12.zip), con SHA-256 56581f90db321581c5381193d796fffcf2d24b2f8fed2160a6c6a3baa67f2c4f. Los paquetes están en dist/, fuera de Git.

## Pendientes de verificación

Windows 10 y 11 en equipos limpios, instalación interactiva, desinstalación y actualización, pruebas de escritorio en Linux y macOS, distribución firmada, revisión manual de licencias, teclados físicos y lectores de pantalla, IME completo, suspensión y cambio de monitor, fallos reales de energía, permisos y disco lleno, latencia de interfaz y uso prolongado. Los resultados de rendimiento parciales están en PERFORMANCE.md. El alcance por versión se detalla en ROADMAP.md.

## Capturas de la ventana nativa

[Página inicial](screenshots/vacio.png) · [Claro](screenshots/claro.png) · [Oscuro](screenshots/oscuro.png) · [Foco y centrado](screenshots/foco.png) · [Markdown](screenshots/markdown.png) · [Configuración de compromiso](screenshots/compromiso.png)
