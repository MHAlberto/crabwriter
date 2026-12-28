# ADR 0015 · Comparar revisiones por palabras

Aceptado para la versión 0.3.5. Amplía los ADR 0003 y 0012.

## Historial local

Guardar revisión envía al trabajador una instantánea del documento actual. El trabajador escribe Markdown con creación exclusiva en el directorio de revisiones del documento. La vista de la hoja y el archivo de origen permanecen intactos. El nombre incluye la hora UTC, un marcador manual y un identificador aleatorio. La rotación conserva por separado hasta 10 copias manuales y 30 automáticas por texto. El límite individual sigue en 16 MiB. La versión 0.3.0 interpretaría todas las copias como automáticas y podría rotarlas al guardar.

La comparación lee solo revisiones del directorio del documento abierto y regresa con documento, generación y revisión. La vista comprueba los tres al recibir y al mostrar. Compara el título y el cuerpo, incluidos los marcadores de imágenes. Las definiciones de datos binarios quedan fuera de la comparación visual. Restaurar o exportar utiliza el documento histórico completo.

## Resumen

Se reutiliza similar 2.7 con un plazo compartido de 400 ms para los algoritmos de comparación. Cada bloque de líneas diferentes se segmenta con unicode-segmentation, ya empleado por el editor, para distinguir espacios, puntuación y palabras sin cortar las marcas combinantes. Ambos paquetes se distribuyen con licencias MIT o Apache 2.0 y conservan sus avisos en el empaquetado.

Se procesan hasta 256 KiB de bloques cambiados y se presentan hasta 80 fragmentos y 24 000 bytes de contexto y cambios. Si se agota un límite se indica que la vista es parcial. La vista alternativa muestra hasta 160 líneas de 450 caracteres. Los contadores de palabras representan diferencias entre dos versiones y pueden incluir texto pegado. El historial de tiempo usa los registros de actividad del perfil, independientes del historial de revisiones.
