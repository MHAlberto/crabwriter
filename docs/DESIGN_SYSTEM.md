# Sistema visual

La página es continua. El cuerpo usa 20 puntos lógicos y 33 de interlínea, con ancho máximo de 744. En la cabecera, el título de 19 (16 en espacios estrechos) se alinea con el cuerpo. El contador de 14 y el estado de 13 ocupan el extremo derecho. En modo minimalista el título de 36 vuelve al cuerpo desplazable. La apariencia admite tamaños de 14 a 32, interlineado de 120 a 210 % y columna de 440 a 920 puntos, limitada por el espacio disponible. El motor de ventana aplica el escalado físico. El ajuste de 150 % del recorrido es una simulación de zoom de egui.

| Elemento | Día | Noche |
| --- | --- | --- |
| Fondo | #FFFFFF | #141414 |
| Tinta | #171717 | #EEEEEE |
| Secundario | #737373 | #A0A0A0 |
| Selección | #CBCBCB | #515151 |

Lora es la fuente editorial inicial. Las alternativas incluidas se eligen en Apariencia. La barra flotante usa tinta y fondo invertidos. Al fijarla, el mismo conjunto de acciones se sitúa debajo del título. La selección conserva los delimitadores Markdown. El menú ocupa hasta 548 puntos a la izquierda y separa navegación y contenido. Ambas columnas se desplazan por separado. Esc, la flecha de retorno y un clic fuera del panel devuelven el foco a la hoja. Las vistas independientes regresan con Esc o Volver al texto. Evita sombras, divisores decorativos y colores de acento. Comprueba los controles con textos largos, teclado y distintas escalas antes de promover una compilación.

## Biblioteca y consultas

Lora de 40 puntos identifica las vistas, 22 puntos los apartados y 29 las cifras. Los textos secundarios emplean gris #606060 o #B0B0B0 y los fondos de lectura secundaria #F4F4F4 o #232323. Una barra lateral con iconos dibujados en egui conserva el orden Biblioteca, Proyectos, Estadísticas, Calendario y Análisis. Por debajo de 860 puntos la navegación pasa arriba. En el tamaño mínimo conserva los cinco iconos con nombre y atajo al pasar el puntero.

Las portadas usan la inicial del título y un paisaje de líneas que cambia con el nombre. Se dibujan localmente y no se almacenan en los libros. La cifra mensual del calendario responde al mes visible. Las barras de actividad conducen al detalle del día. El calendario indica el día actual con un punto y la selección con tinta invertida.
