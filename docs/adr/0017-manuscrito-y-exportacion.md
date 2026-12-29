# ADR 0017 · Fidelidad del manuscrito y exportación editorial

Decisión inicial para el modelo de salida, ampliada por el [ADR 0018](0018-edicion.md). El perfil se mantiene en el esquema 8 y el contenedor .cw conserva sus versiones 1 y 2.

## Decisión

El búfer sigue siendo la única fuente editable. Las escenas se desplazan como intervalos de bytes UTF-8 validados, junto con las marcas de procedencia por byte. Los separadores mantienen su posición relativa. El cambio ocupa un grupo de deshacer. El historial de tiempo por posición conserva su significado anterior. Preparar una exportación, leer el libro o hacer una copia de respaldo mantiene abierta la sesión.

La búsqueda y el vocabulario comparan texto en NFC sin modificar el original. La búsqueda local distingue mayúsculas. La biblioteca convierte a minúsculas y devuelve hasta 200 apariciones sin solapamiento. Cada fragmento identifica en bytes la parte que se resalta. La selección del cuerpo usa escalares del original. Al abrir el resultado se compara la huella del texto con la calculada durante la búsqueda. Si ha cambiado se omite la selección. Las coincidencias del título se identifican como tales y abren el documento.

## Capacidad

El trabajador de almacenamiento calcula el espacio restante del JSON compacto del libro y cuánto puede ocupar el capítulo si se sustituye. Descuenta el título en el índice y el Markdown con sus escapes JSON. Los datos llegan con la respuesta de apertura, guardado o modificación del proyecto. En la hoja se avisa cuando queda menos de 1 MiB tras la última operación. El límite de 16 MiB se aplica al libro completo.

El trabajo de portapapeles calcula el tamaño con la imagen y la selección que se va a sustituir. Comprueba la revisión y la selección al regresar. El guardado vuelve a verificar tanto el tamaño como los cambios externos. Si el archivo combinado no cabe, el original queda intacto y se conserva el borrador del capítulo siempre que éste haya podido guardarse. Una edición posterior permite reintentar. Un conflicto externo sigue bloqueando el reemplazo. El destino de Guardar como debe ser nuevo.

## Salidas

El trabajador de exportación convierte cada línea de la instantánea en un bloque y tramos de texto con estilo. El formato cubre los tres niveles de encabezados de la barra bajo el título del capítulo, viñetas, números, el separador de escena, negrita, cursiva y tachado. El emparejamiento conserva aperturas incompletas y trata como literal el contenido de líneas con más de 4096 marcas. No admite Markdown completo, listas anidadas ni estilos entre párrafos. Las imágenes siguen su ruta de validación y codificación propia.

- DOCX incluye estilos de título, saltos de capítulo y propiedades del documento. Las listas llevan sangría y prefijos de texto. Word no las renumera automáticamente.
- EPUB usa elementos de lista y énfasis, índice por capítulo y metadatos del proyecto. Al exportar un solo documento fuera de la compilación del proyecto se usa su propio título sin atribuirle la autoría del libro activo.
- PDF y Typst mantienen la maquetación configurable. La portadilla admite datos explícitos. Al exportar el proyecto se usan como valores predeterminados los datos del libro. Lora proporciona el cuerpo y Libertinus Serif integrada en Typst aporta la variante cursiva.
- Se escapan los valores de XML y los literales Typst. Markdown y TXT conservan el tratamiento anterior. El modelo de salida no se persiste ni modifica el texto original.

El ADR 0018 añade importación básica de DOCX, comentarios persistentes y sustitución por lotes. Sigue pendiente el intercambio de marcas de Word.
