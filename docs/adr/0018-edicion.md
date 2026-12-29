# ADR 0018 · Entrega y revisión editorial

Aceptado para 0.4.0. Amplía los ADR 0010, 0015, 0016 y 0017.

## Perfil

Se respalda la base bajo bloqueo exclusivo y se migra del esquema 8 o anterior al 9 en la transacción que valida el catálogo. Las vistas anteriores reciben valores vacíos para respuestas, resolución, fichas y decisiones. Cada documento conserva sus propios datos al heredar las preferencias generales. Los cambios se guardan con la vista al confirmar, guardar, salir o navegar. El contenedor .cw sigue en sus versiones 1 y 2. El perfil y las copias automáticas se almacenan sin cifrar.

Los comentarios se anclan a una selección de hasta 300 caracteres y su posición. Si la cita se desplaza, se busca una coincidencia única antes de volver a seleccionarla. Ante un fragmento ausente o ambiguo el autor puede vincularlo de nuevo. Las respuestas y el estado quedan fuera de la exportación.

Una comparación contra la hoja usa la revisión anterior, el número de línea original y el contenido del cambio para identificar decisiones. Las decisiones de aceptación persisten y pueden revocarse. Rechazar restaura texto mediante el búfer y se puede deshacer. La comparación entre dos guardados sigue siendo de lectura. El botón para continuar necesita que exista la revisión elegida. Conviene protegerla como favorita antes de comenzar. El límite sigue siendo de 80 bloques por comparación. La aplicación no intercambia marcas de control de cambios con Word.

## Importación y prueba de página

El trabajador lee únicamente word/document.xml de un DOCX sin contraseña. ZIP admite entradas almacenadas y Deflate. Se limita la entrada a 32 MiB, 4096 miembros y 16 MiB de XML descomprimido. El análisis XML deshabilita DTD, limita los nodos a 500 000 y rechaza estructuras de más de 96 niveles. No se siguen relaciones ni se extraen archivos al sistema. El informe precede a la creación exclusiva de un borrador independiente. Se importan párrafos, títulos habituales, énfasis y tachado. Las tablas se aplanan. Se omiten imágenes, notas al pie, cabeceras de página, numeración automática y comentarios. Se toma el texto final de las revisiones habituales del cuerpo.

El trabajador de exportación genera una página PNG a 105 ppp en una carpeta temporal con el mismo código Typst, tamaño y fuente del PDF. El límite es de 60 segundos por solicitud. Se descartan vistas previas de otro documento o revisión. Los perfiles son ajustes rápidos de papel, margen y cuerpo. Requiere Typst instalado y disponible en PATH.

## Reemplazar en un libro

Con un capítulo nativo abierto y guardado, el trabajador de almacenamiento calcula hasta 1000 apariciones literales, con equivalencia canónica y distinción de mayúsculas. Se excluyen títulos y líneas de imagen. Si hay más coincidencias se pide acotar la búsqueda. El trabajador verifica el archivo completo y vuelve a calcular las apariciones al aplicar. Escribe una copia .cw exclusiva en backups antes de sustituir el libro mediante un temporal. Si falla el respaldo o la comprobación de la huella se conserva el original. Deshacer verifica tanto la copia como el archivo modificado antes de restaurar. Se ofrece para el lote inmediato en la misma sesión y capítulo. Las copias permanecen en el perfil hasta que el usuario las retire.

## Escenas

El tablero presenta hasta 1000 escenas del capítulo actual. Los separadores siguen en Markdown. Las fichas tienen UUID local, título, descripción, punto de vista y estado. La asociación usa fragmentos de inicio y fin y, en segundo término, la posición. Al mover una tarjeta se desplaza el bloque junto con sus marcas de procedencia. El tiempo histórico permanece asociado a su posición. Las reescrituras simultáneas, las escenas idénticas y los cambios manuales de separadores pueden necesitar revisión de las fichas. Las fichas con datos que quedan sin correspondencia se conservan en el perfil. No se trasladan escenas entre capítulos.
