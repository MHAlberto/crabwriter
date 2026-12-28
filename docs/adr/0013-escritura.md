# ADR 0013 · Párrafos, ilustraciones y revisión local

Aceptado en 0.3.0. Amplía los ADR 0004, 0007, 0008, 0010 y 0011.

## Hoja

La geometría de las filas de egui se modifica sobre una copia de la composición compartida. Cada ajuste de fila desplaza también el cursor, la selección y las marcas. El espacio de 0 a 150 % se mide sobre el tamaño de letra. Se aplica tras un LF entre párrafos y al último renglón recién abierto. Se omite al ajustar por ancho y junto a renglones vacíos ya existentes. El texto original y la convención de fin de línea se conservan. La estadística cuenta cada línea con contenido como párrafo.

El perfil redb pasa al esquema 7. La apertura de un perfil de 0 a 6 mantiene el bloqueo mientras prepara una copia sin reemplazo. La validación del catálogo y el cambio de esquema comparten transacción. La vista anterior recibe 65 % sin perder el interlineado. La preferencia se guarda por documento y se hereda al crear otro.

## Ilustraciones

El cuerpo contiene una línea como `![Mapa][cw-abcdef123456]`. Tras el cuerpo se escriben dos LF y una definición Markdown por imagen, con la forma `[cw-abcdef123456]: data:image/png;base64,…`. Se separan únicamente definiciones finales de la forma reservada que tengan referencia e identificador hexadecimal de doce posiciones. No se consultan URL ni rutas del archivo. El lector Markdown de otra aplicación puede bloquear las imágenes de datos. Se mantienen las versiones 1 y 2 del contenedor .cw. Las versiones previas del editor pueden mostrar el código de la imagen.

Cada pegado toma la revisión, la generación, el documento y la selección. Un cambio durante la espera descarta la inserción. La lectura del portapapeles y la preparación de miniaturas tienen un trabajo cada una con un canal de respuesta de capacidad uno. La vista recibe píxeles RGBA. El historial mantiene las imágenes en memoria para rehacer. Al guardar se incluyen las definiciones referenciadas. Al eliminar una imagen, las revisiones y copias de seguridad anteriores pueden conservarla.

- El portapapeles debe ofrecer píxeles. Se aceptan hasta 8192 px por lado y 24 megapíxeles después de obtener los datos del sistema. El proveedor puede asignar memoria antes de esa comprobación.
- Se reduce a 1600 px de lado mayor como máximo y, si es necesario, a 1024 o 768. El PNG no supera 3 MiB. Se permiten 24 inserciones y 8 MiB codificados por documento abierto. Tras borrar imágenes, guardar y volver a abrir libera las anteriores.
- El límite del archivo completo sigue en 16 MiB, incluyendo todos los capítulos y el escape JSON. Un libro muy cargado puede sobrepasarlo al guardar. Si ocurre, conserva la sesión y guarda el capítulo por separado o deshaz el último pegado.
- EPUB y DOCX empaquetan el PNG. Typst recibe un SVG generado localmente con los datos PNG validados y texto escapado. TXT y la voz usan la descripción. El editor conserva visible el marcador para poder editarlo, moverlo y eliminarlo.

## Revisión

El diccionario es_MX y las reglas en español trabajan localmente. Se excluyen zonas reconocidas de código, vínculos e imágenes con una máscara que preserva los índices escalares. Se combinan los resultados ordenados sin superponer rangos. Se priorizan variantes de tilde y se limita la búsqueda secundaria por n-gramas a tres términos por grupo de 32. Las reglas tienen un presupuesto de aproximadamente mil avisos. Una omisión contextual se aplica a la misma regla y fragmento durante la sesión del documento. No se incorporan reglas al léxico. Las marcas esperan 750 ms tras la edición y respetan lectura, composición, compromiso y las opciones de concentración.

## Procedencia

Se reutilizan [arboard 3.7.0](https://github.com/1Password/arboard), [base64 0.23.1](https://github.com/marshallpierce/rust-base64) e [image 0.25.10](https://github.com/image-rs/image), disponibles bajo MIT o Apache 2.0. El empaquetado incorpora los avisos en THIRD_PARTY.txt. Las reglas son propias y el léxico mantiene la [licencia descrita en el ADR 0011](0011-menu.md).
