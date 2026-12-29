# Archivos, conflictos y recuperación

## Dónde vive la biblioteca

La aplicación usa `DatosCrabWriter` junto al ejecutable cuando puede crear ahí un perfil. En la instalación habitual de Windows es `%LOCALAPPDATA%\Programs\CrabWriter\DatosCrabWriter`. Se conserva al desinstalar. Si la carpeta no permite crear archivos, el programa está en un paquete .app o se instaló en /usr o /opt, se usa el perfil de usuario. En Windows la ubicación anterior es `%LOCALAPPDATA%\MHAlberto\CrabWriter\data`. Para ubicar el perfil actual consulta Biblioteca → Dónde se guarda mi biblioteca. CRABWRITER_DATA_DIR tiene prioridad sobre estas opciones.

Si existe un perfil anterior y el instalador está en la carpeta local de aplicaciones del usuario, el primer inicio copia bajo bloqueo la base, los libros, los borradores, el léxico, la recuperación y los respaldos a una carpeta temporal. Prepara la migración y sólo entonces publica la carpeta nueva. El original permanece intacto. La copia y el original evolucionan por separado. Si ya existe la base junto al ejecutable, se conserva. Si ya hay perfil anterior y usas un ejecutable en otra ubicación, se conserva ese perfil anterior para evitar duplicar documentos en una carpeta que podría ser compartida. Si una biblioteca existente queda inaccesible, se informa del error para impedir que se confunda con una nueva.

Cierra la app antes de trasladar una biblioteca. Copia toda la carpeta de datos. Al abrirla desde otra ubicación se ajustan las rutas internas de books y documents. Las entradas externas conservan su ubicación y debes respaldarlas por separado. Un bloqueo exclusivo evita dos escritores simultáneos en el mismo perfil.

| Ruta del perfil | Uso |
| --- | --- |
| documents/ | Borradores Markdown por UUID |
| books/*.cw | Proyecto autónomo con metadatos, capítulos y texto Markdown |
| books/<id>/book.toml | Orden, autor, meta, títulos y estado de los capítulos |
| books/<id>/chapters/ | Markdown por UUID de capítulo |
| activity.redb | Catálogo, vistas, vocabulario y sesiones |
| backups/<id>/ | Hasta 30 versiones automáticas y 10 manuales por documento, más las favoritas protegidas |
| recovery/ | Copia pendiente de reconciliación |
| lexicon.txt | Lista opcional importada localmente |

Abrir un archivo externo lo conserva en su ubicación. Se aceptan archivos normales de texto UTF-8 sin NUL de hasta 16 MiB. La misma cota se aplica al conjunto de capítulos reunidos para exportar. El primer guardado de un documento no requiere diálogo. Guardar como y exportar exigen destinos nuevos. Al guardar como se selecciona la nueva copia.

Con cambios se espera una pausa de 850 ms y se intenta guardar a los ocho segundos de escritura continua cuando el trabajador queda libre. La composición IME puede aplazarlo. Primero se guarda el texto pendiente. Se comprueba SHA-256 contra la versión leída, se protege la versión anterior, se sincroniza un temporal vecino y se vuelve a comprobar el original antes de reemplazar. En Unix se sincroniza además el directorio. Un error mantiene el documento modificado y ofrece Guardar como. Si el último archivo cambió y queda un pendiente distinto al reiniciar, se recupera en otro borrador. Los archivos eliminados externamente no se recrean en silencio.

El esquema 9 de redb guarda valores JSON. Antes de migrar se cierra la base bajo el bloqueo del perfil, se guarda una copia en backups/activity-vN-UUID.redb y se vuelve a abrir. Si la copia falla se cancela la migración. Para recuperar una vista antigua, con ambas versiones cerradas, usa una copia del perfil en otra carpeta y sustituye allí activity.redb por la copia de la versión deseada. La copia sólo contiene la base de datos. Conserva también documentos y originales externos. En la misma transacción se abre el catálogo, se valida su lectura y se registra el paso de 0, 1, 2, 3, 4, 5, 6, 7 u 8 a 9. En vistas sin preferencia de ortografía se aplica AfterFocus. Las omisiones son temporales y las palabras añadidas se conservan en el vocabulario del catálogo. Si falta la configuración tipográfica, se aplican los valores 20, 165 % de interlineado, 65 % entre párrafos y 744 de ancho, con barra flotante. Al guardar la vista se materializan los campos. El ejecutable de un esquema anterior no abre perfiles actualizados. Para probar versiones distintas usa CRABWRITER_DATA_DIR con carpetas separadas. Una versión desconocida detiene la apertura del perfil. Las sesiones se actualizan por UUID y secuencia creciente. Si falla la confirmación, usa Reintentar actividad antes de cerrar. El cierre de una sesión y el reemplazo de un Markdown no constituyen una transacción conjunta. Un cierre abrupto puede perder actividad y el intervalo reciente sin guardar. Si falta el último archivo y no existe pendiente, se puede abrir otro desde el menú.

## Formato de proyecto

El [formato .cw](adr/0010-proyectos.md) incluye todos los capítulos en un solo archivo. Los contenidos de recuperación y las revisiones son Markdown del capítulo individual, identificados por la entrada de biblioteca. El guardado comprueba el archivo .cw completo. Si otra aplicación modificó cualquier capítulo o los metadatos, conserva el borrador en otra ruta mediante Guardar como. Las copias de proyecto se crean únicamente sobre destinos nuevos.

## Recuperar y proteger un manuscrito

Los proyectos .cw 1 se leen directamente. Las fichas y el plan de entrega requieren .cw 2. Una versión que solo admite el formato anterior debe rechazar estos archivos. Las cubiertas de biblioteca y las notas al margen se guardan en el perfil. Guarda una copia del perfil y del proyecto antes de abrirlos en otra versión.

Las [revisiones manuales](adr/0015-revisiones.md) incluyen el texto actual de la hoja y se guardan dentro del perfil. La vista por palabras resume fragmentos con contexto. En la vista por líneas se muestran hasta 160 cambios de línea con 450 caracteres por línea. La restauración y la exportación usan el texto completo. La comparación se invalida cuando cambia el documento. Deshacer revierte juntos el cuerpo y el título restaurados. La vista en columnas permite recuperar bloques. Las [favoritas](adr/0016-sesiones-y-novela.md) se conservan fuera de la rotación y pueden ocupar espacio indefinidamente. Evita información sensible en los nombres de revisión.

El respaldo externo se activa eligiendo una carpeta fuera del perfil. Usa otra unidad para protegerte de una avería del disco principal. En cada ejecución se crea una copia por archivo al guardarlo. Durante esa ejecución se verifica su huella antes de actualizarla. Si cambió externamente, conserva ambas versiones y avisa. Al editar capítulos de un .cw se copia el proyecto entero. En un proyecto antiguo con manifiesto independiente, respalda también la carpeta completa. Las copias de sesiones anteriores quedan a tu cargo.

Archivo permite crear una copia protegida .cw.age. Para recuperarla elige Descifrar, introduce la contraseña y selecciona otro nombre .cw. Se valida la estructura antes de crear el destino. Guarda la contraseña por separado. No hay mecanismo de recuperación de contraseñas.

## Límites

La comprobación antes del reemplazo deja una ventana de carrera con programas externos que no cooperan. No se vigilan cambios en tiempo real ni se garantiza durabilidad ante pérdida de alimentación, volúmenes de red o ACL especiales. Existe un límite de revisiones por documento, sin cuota global. Los archivos pueden tener varias copias locales. Respalda el perfil y los archivos externos con la aplicación cerrada.

## Edición en la 0.4.0

Las fichas de escena, los comentarios y las decisiones de revisión residen en el perfil local. Copia también ese perfil si cambias de equipo. Los archivos .cw y las exportaciones editoriales no incluyen estos datos privados. El libro .cw sí incluye las fichas generales del proyecto y la sinopsis del capítulo.

Antes de un reemplazo múltiple se guarda el libro completo sin cifrar en `backups/antes-de-reemplazar-UUID.cw`. Usa Deshacer último reemplazo mientras sigas en el mismo capítulo y antes de modificar el archivo. Más tarde, copia el respaldo a una ruta nueva y ábrelo como proyecto para revisar el contenido antes de decidir qué recuperar. Conserva el libro actual hasta verificar la copia. Consulta el [ADR 0018](adr/0018-edicion.md).
