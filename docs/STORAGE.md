# Archivos, conflictos y recuperación

El perfil sale de ProjectDirs para MHAlberto/CrabWriter, normalmente %LOCALAPPDATA%\MHAlberto\CrabWriter\data en Windows. CRABWRITER_DATA_DIR lo reemplaza antes del arranque. La ruta de cada archivo se consulta sobre el estado de guardado. Un bloqueo exclusivo de perfil evita dos escritores de CrabWriter en la misma carpeta.

| Ruta del perfil | Uso |
| --- | --- |
| documents/ | Borradores Markdown por UUID |
| books/<id>/book.toml | Orden, autor, meta, títulos y estado de los capítulos |
| books/<id>/chapters/ | Markdown por UUID de capítulo |
| activity.redb | Catálogo, vistas, vocabulario y sesiones |
| backups/<id>/ | Hasta 30 versiones previas no vacías por documento |
| recovery/ | Copia pendiente de reconciliación |
| lexicon.txt | Lista opcional importada localmente |

Abrir un archivo externo lo conserva en su ubicación. Se aceptan archivos normales de texto UTF-8 sin NUL de hasta 16 MiB. La misma cota se aplica al conjunto de capítulos reunidos para exportar. El primer guardado de un documento no requiere diálogo. Guardar como y exportar exigen destinos nuevos. Al guardar como se selecciona la nueva copia.

Con cambios se espera una pausa de 850 ms y se intenta guardar a los ocho segundos de escritura continua cuando el trabajador queda libre. La composición IME puede aplazarlo. Primero se guarda el texto pendiente. Se comprueba SHA-256 contra la versión leída, se protege la versión anterior, se sincroniza un temporal vecino y se vuelve a comprobar el original antes de reemplazar. En Unix se sincroniza además el directorio. Un error mantiene el documento modificado y ofrece Guardar como. Si el último archivo cambió y queda un pendiente distinto al reiniciar, se recupera en otro borrador. Los archivos eliminados externamente no se recrean en silencio.

El esquema 3 de redb guarda valores JSON. Antes de migrar se cierra la base bajo el bloqueo del perfil, se guarda una copia en backups/activity-vN-UUID.redb y se vuelve a abrir. Si la copia falla se cancela la migración. Para recuperar una vista antigua, con ambas versiones cerradas, usa una copia del perfil en otra carpeta y sustituye allí activity.redb por la copia de la versión deseada. La copia sólo contiene la base de datos. Conserva también documentos y originales externos. En la misma transacción se abre el catálogo, se valida su lectura y se registra el paso de 0, 1 o 2 a 3. Si falta la configuración tipográfica, se aplican los valores 20, 165 % y 744, con barra flotante. Al guardar la vista se materializan los campos. El ejecutable de un esquema anterior no abre perfiles actualizados. Para probar versiones distintas usa CRABWRITER_DATA_DIR con carpetas separadas. Una versión desconocida detiene la apertura del perfil. Las sesiones se insertan una sola vez por UUID. El cierre de una sesión y el reemplazo de un Markdown no constituyen una transacción conjunta. Un cierre abrupto puede perder actividad y el intervalo reciente sin guardar. Si falta el último archivo y no existe pendiente, se puede abrir otro desde el menú.

## Límites

La comprobación antes del reemplazo deja una ventana de carrera con programas externos que no cooperan. No se vigilan cambios en tiempo real ni se garantiza durabilidad ante pérdida de alimentación, volúmenes de red o ACL especiales. Existe un límite de revisiones por documento, sin cuota global. Los archivos pueden tener varias copias locales. Respalda el perfil y los archivos externos con la aplicación cerrada.
