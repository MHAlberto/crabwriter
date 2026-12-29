# Privacidad

CrabWriter no necesita cuenta ni envía documentos, estadísticas o pulsaciones a servidores. No hay telemetría ni actualización automática. La revisión usa el diccionario integrado de español de México, el vocabulario del perfil y una lista opcional, todo en el equipo. El portapapeles sigue las preferencias del sistema. El compilador Typst instalado por el usuario recibe texto y fuente en un directorio temporal cuando se solicita PDF.

El perfil guarda rutas, títulos, posición, actividad, vocabulario, borradores y copias anteriores en claro. Archivar oculta una entrada en la biblioteca. No elimina los datos. Guardar en una carpeta sincronizada por otra aplicación queda bajo las preferencias de esa aplicación. Para retirar datos revisa tanto el perfil como los archivos externos y sus copias con el programa cerrado.

El sitio de descarga es independiente del editor y está alojado en GitHub Pages. Incluye tipografía e imágenes locales y carece de analítica añadida. El descargador opcional usa la conexión a GitHub para obtener el instalador y verificarlo. No accede al perfil del editor.

Los proyectos .cw contienen el título, el nombre de autor si se proporcionó, el texto de todos los capítulos y sus fichas, incluidas las sinopsis y el diccionario del libro. Las fichas se omiten al exportar el manuscrito. Los nombres de revisiones son visibles en la carpeta de respaldos. El CSV de actividad incluye identificadores de documento, fechas, horarios y conteos. Revisa ese archivo antes de compartirlo. El historial y las sesiones quedan en el perfil. La carpeta DatosCrabWriter puede estar junto al ejecutable. Al compartir una versión portátil, distribuye únicamente los archivos del programa. La primera actualización en una instalación personal puede dejar una copia del perfil en su ruta anterior.

En **Actualizar**, Buscar actualizaciones consulta la API pública de GitHub. Descargar y verificar pide el paquete publicado para el sistema. GitHub y sus servidores de descarga reciben los datos habituales de una conexión HTTPS, incluida la dirección IP. Las peticiones usan el identificador CrabWriter y omiten el manuscrito, las rutas, las preferencias y los identificadores de sesión. Abrir la sección por sí solo no contacta con GitHub.

La biblioteca conserva en el equipo la miniatura de la portada, etiquetas, notas, citas y la ruta opcional de respaldo. La papelera oculta entradas sin borrar archivos. La copia .cw.age protege únicamente su propio contenido. El archivo de trabajo, los archivos recuperados .cw, los respaldos externos, el historial y el perfil siguen en claro.

Al pedir lectura en voz alta se entrega el texto o la selección por entrada estándar a un proceso del equipo. En Windows usa System.Speech, en macOS say y en Linux espeak-ng. El audio ambiental se sintetiza localmente y se reproduce desde un archivo temporal. Las consultas de instaladores anteriores utilizan el mismo canal manual de GitHub que las actualizaciones.
