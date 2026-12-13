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
| backups/<id>/ | Hasta 30 versiones previas no vacías por documento |
| recovery/ | Copia pendiente de reconciliación |
| lexicon.txt | Lista opcional importada localmente |

Abrir un archivo externo lo conserva en su ubicación. Se aceptan archivos normales de texto UTF-8 sin NUL de hasta 16 MiB. La misma cota se aplica al conjunto de capítulos reunidos para exportar. El primer guardado de un documento no requiere diálogo. Guardar como y exportar exigen destinos nuevos. Al guardar como se selecciona la nueva copia.

Con cambios se espera una pausa de 850 ms y se intenta guardar a los ocho segundos de escritura continua cuando el trabajador queda libre. La composición IME puede aplazarlo. Primero se guarda el texto pendiente. Se comprueba SHA-256 contra la versión leída, se protege la versión anterior, se sincroniza un temporal vecino y se vuelve a comprobar el original antes de reemplazar. En Unix se sincroniza además el directorio. Un error mantiene el documento modificado y ofrece Guardar como. Si el último archivo cambió y queda un pendiente distinto al reiniciar, se recupera en otro borrador. Los archivos eliminados externamente no se recrean en silencio.

El esquema 5 de redb guarda valores JSON. Antes de migrar se cierra la base bajo el bloqueo del perfil, se guarda una copia en backups/activity-vN-UUID.redb y se vuelve a abrir. Si la copia falla se cancela la migración. Para recuperar una vista antigua, con ambas versiones cerradas, usa una copia del perfil en otra carpeta y sustituye allí activity.redb por la copia de la versión deseada. La copia sólo contiene la base de datos. Conserva también documentos y originales externos. En la misma transacción se abre el catálogo, se valida su lectura y se registra el paso de 0, 1, 2, 3 o 4 a 5. En vistas sin preferencia de ortografía se aplica AfterFocus. Las omisiones son temporales y las palabras añadidas se conservan en el vocabulario del catálogo. Si falta la configuración tipográfica, se aplican los valores 20, 165 % y 744, con barra flotante. Al guardar la vista se materializan los campos. El ejecutable de un esquema anterior no abre perfiles actualizados. Para probar versiones distintas usa CRABWRITER_DATA_DIR con carpetas separadas. Una versión desconocida detiene la apertura del perfil. Las sesiones se insertan una sola vez por UUID. El cierre de una sesión y el reemplazo de un Markdown no constituyen una transacción conjunta. Un cierre abrupto puede perder actividad y el intervalo reciente sin guardar. Si falta el último archivo y no existe pendiente, se puede abrir otro desde el menú.

## Formato de proyecto

El [formato .cw](adr/0010-proyectos.md) incluye todos los capítulos en un solo archivo. Los contenidos de recuperación y las revisiones son Markdown del capítulo individual, identificados por la entrada de biblioteca. El guardado comprueba el archivo .cw completo. Si otra aplicación modificó cualquier capítulo o los metadatos, conserva el borrador en otra ruta mediante Guardar como. Las copias de proyecto se crean únicamente sobre destinos nuevos.

## Límites

La comprobación antes del reemplazo deja una ventana de carrera con programas externos que no cooperan. No se vigilan cambios en tiempo real ni se garantiza durabilidad ante pérdida de alimentación, volúmenes de red o ACL especiales. Existe un límite de revisiones por documento, sin cuota global. Los archivos pueden tener varias copias locales. Respalda el perfil y los archivos externos con la aplicación cerrada.
