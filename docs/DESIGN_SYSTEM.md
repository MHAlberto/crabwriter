# Sistema visual

La página es continua. El cuerpo usa 20 puntos lógicos y 33 de interlínea, con ancho máximo de 744. En la cabecera, el título de 19 (16 en espacios estrechos) se alinea con el cuerpo. El contador de 14 y el estado de 13 ocupan el extremo derecho. En modo minimalista el título de 36 vuelve al cuerpo desplazable. La apariencia admite tamaños de 14 a 32, interlineado de 120 a 210 % y columna de 440 a 920 puntos, limitada por el espacio disponible. El motor de ventana aplica el escalado físico. El ajuste de 150 % del recorrido es una simulación de zoom de egui.

| Elemento | Día | Noche |
| --- | --- | --- |
| Fondo | #FFFFFF | #141414 |
| Tinta | #171717 | #EEEEEE |
| Secundario | #737373 | #A0A0A0 |
| Selección | #CBCBCB | #515151 |

Lora es la fuente editorial inicial. Las alternativas incluidas se eligen en Apariencia. La barra flotante usa tinta y fondo invertidos. Al fijarla, el mismo conjunto de acciones se sitúa debajo del título. La selección conserva los delimitadores Markdown. Todas las secciones comparten el menú y la cabecera. La columna de navegación y el contenido se desplazan por separado. Esc y Volver al texto devuelven el foco a la hoja. Evita sombras, divisores decorativos y colores de acento. Comprueba los controles con textos largos, teclado y distintas escalas antes de promover una compilación.

## Biblioteca y consultas

Lora de 40 puntos identifica las vistas, 22 puntos los apartados y 29 las cifras. Los textos secundarios emplean gris #606060 o #B0B0B0 y los fondos de lectura secundaria #F4F4F4 o #232323. La misma lista ordenada alimenta los doce botones laterales y el selector superior para anchos inferiores a 860 puntos. Los iconos se dibujan en egui. La única excepción cromática del editor es la línea ondulada bajo palabras pendientes. Usa rojo oscuro sobre papel claro y rojo coral en modo oscuro. La forma identifica la marca sin depender del color. En Ortografía las sugerencias se agrupan por aparición.

Las portadas usan la inicial del título y un paisaje de líneas que cambia con el nombre. Se dibujan localmente y no se almacenan en los libros. La cifra mensual del calendario responde al mes visible. Las barras de actividad conducen al detalle del día. El calendario indica el día actual con un punto y la selección con tinta invertida.
