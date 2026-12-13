# ADR 0010 · Proyectos CrabWriter y biblioteca persistente

Aceptada en 0.1.1-dev. Amplía las decisiones 0002, 0003 y 0009.

## Formato

Un proyecto nuevo tiene extensión .cw y se codifica como JSON UTF-8 de hasta 16 MiB, incluido el texto escapado. `format` debe ser `CrabWriter` y `version` es 1. `book` contiene la versión de manuscrito, UUID, título, autor, idioma, meta y el orden de capítulos con UUID, título y estado. `markdown` asocia a cada UUID su texto Markdown completo. No se resuelven rutas contenidas en el proyecto. Se rechazan identificadores vacíos o repetidos en el índice, capítulos sin contenido asociado, NUL, archivos ilegibles y versiones desconocidas. Véase la [plantilla](../../examples/Mi%20primer%20libro.cw).

El documento abierto conserva una única fuente editable. Las revisiones y los pendientes guardan el Markdown del capítulo. El trabajador verifica la huella SHA-256 de todo el contenedor antes de reconstruirlo y sustituirlo desde un archivo temporal. La identidad de una entrada combina ruta y capítulo, lo que permite distinguir dos copias del mismo manuscrito. El coste de escritura crece con el tamaño total. Se mantiene la apertura de proyectos TOML anteriores sin convertir los originales.

## Perfil y continuidad

La base redb pasa al esquema 4 con copia previa. El catálogo almacena raíz, proyecto activo, capítulo por entrada y recuento al abrir o guardar. Los campos ausentes admiten valores predeterminados. La reubicación de referencias internas se confirma en una transacción independiente que puede repetirse al iniciar. La copia inicial de una biblioteca anterior se prepara en un directorio temporal bajo bloqueo exclusivo.

La aplicación admite Ctrl+O y una ruta .cw como argumento. El instalador interactivo de Windows registra el tipo por usuario si no existe un controlador predeterminado e incluye la opción Abrir con. Ubuntu publica el tipo MIME y el argumento %f. En macOS usa la acción Abrir. No se ha implementado reenvío de archivos a una instancia que ya esté abierta.

## Interfaz

Biblioteca, Proyectos, Estadísticas, Calendario y Análisis comparten navegación. El calendario cuenta actividad de escritura por día y el análisis mide el cuerpo actual. Las dos cifras pueden diferir. Ningún gráfico inventa actividad. El análisis en el trabajador cuenta grafemas Unicode y agrupa párrafos por líneas en blanco. La estimación de lectura usa 200 palabras por minuto. El resumen usa sesiones únicas y la duración activa excluye los intervalos largos entre pulsaciones.
