# Cabecera de CrabWriter

Análisis de la ventana del 12 de diciembre de 2026. [Decisión técnica](adr/0009-ventana.md) · [Pruebas](VALIDATION.md) · [Ruta de mejoras](ROADMAP.md)

## Diagnóstico

La versión de partida reservaba una barra del sistema y debajo un panel de 82 puntos, o 98 con el formato fijado. El título, la posición de guardado y el contador competían por una segunda fila. La biblioteca y el menú tenían controles distintos para volver. Las capturas del contenido de egui omitían la barra exterior, lo cual ocultaba esta duplicación en las pruebas gráficas.

La nueva cabecera de Windows ocupa **48 puntos lógicos**, con otros 37 sólo al fijar formato. Se recuperan 34 puntos en la vista normal y 13 en la fijada, además del espacio del marco externo. El título sigue el eje del texto cuando hay espacio. El estado, el recuento y los controles de ventana conservan posiciones separadas. La identidad roja corresponde al icono de la aplicación. La hoja, la selección y los controles permanecen en escala de grises.

![Cabecera en ventana normal](screenshots/claro.png)

## Mapa de interacción

| Zona | Acción principal | Otras interacciones |
| --- | --- | --- |
| Menú | Abrir archivo, proyectos y herramientas | Ctrl+M. Dentro de un panel aparece la flecha de regreso. Esc devuelve el foco al texto. |
| Aa | Fijar u ocultar las herramientas Markdown | Ctrl+Shift+K. En ventanas de menos de 490 puntos el comando también está en Escritura. |
| Título | Editar el encabezado del documento | Intro vuelve al cuerpo. Un título largo se acorta en pantalla y se consulta al pasar el puntero. |
| Espacio vacío entre título y contador | Arrastrar la ventana | Doble clic para maximizar o restaurar. Clic derecho para las acciones de ventana. |
| Palabras y guardado | Abrir calendario | La ayuda muestra la ruta. El estado avisa si hay cambios sin guardar. |
| Minimizar | Enviar al área de aplicaciones de Windows | El documento sigue abierto. |
| Maximizar o restaurar | Cambiar el estado de ventana según el dato del sistema | F11 controla pantalla completa por separado. |
| Cerrar | Pedir cierre y esperar al guardado | Alt+F4 comparte el flujo. Ante un conflicto el editor permanece abierto y ofrece guardar otra copia. |
| Cuatro bordes y esquinas | Cambiar el tamaño con el puntero | Sólo si la ventana está restaurada. |

[Ventana angosta](screenshots/compacta.png) · [Maximizada](screenshots/maximizada.png) · [Restaurada](screenshots/restaurada.png) · [Menú abierto](screenshots/menu.png) · [Formato fijo](screenshots/barra-fija.png) · [Tema oscuro](screenshots/oscuro.png)

## Distribución al cambiar de tamaño

La fila reserva espacio desde ambos extremos antes de medir el título. Los tres botones ocupan 46 × 44 puntos cada uno. Por debajo de 580 puntos de ancho pasan a 36 × 44. El texto completo sigue en el documento y la zona de arrastre se limita al espacio libre.

| Ancho lógico | Estado y recuento | Formato |
| --- | --- | --- |
| Desde 820 puntos | 196 puntos | Aa en la cabecera |
| 590 a 819 | 120 puntos | Aa en la cabecera |
| 490 a 589 | 78 puntos, texto compacto | Aa en la cabecera |
| Menos de 490 | 78 puntos, texto compacto | Menú y atajo |

En un panel de herramientas, Volver al texto sustituye al menú y el espacio central queda disponible para mover la ventana. En pantalla completa aparece la acción para salir. Los botones de formato sólo se ofrecen al editar en los modos compatibles.

## Casos que requieren cuidado

- En concentración, la opción de ocultar la cabecera espera tres segundos sin interacción con la franja. El espacio se conserva para evitar que salte el párrafo. El puntero en la parte superior o Tab la recupera.
- Minimalista oculta la interfaz y Esc permite volver. En compromiso se conserva la salida inmediata F12. Al cerrar durante el compromiso se restaura primero el estado anterior.
- Una composición de texto en curso puede aplazar el cierre. Guarda o cancela la composición y repite la operación si aparece el aviso.
- El cierre espera también a que el trabajador libere redb. Esto elimina la espera fija de las pruebas y evita una reapertura antes de terminar la sesión anterior.
- El menú de ajuste de ventanas de Windows 11 al pasar sobre maximizar, el arrastre entre monitores de distinta escala y los lectores de pantalla necesitan comprobación física. Para usar las decoraciones originales de Windows existe `crabwriter.exe --marco-del-sistema`. Linux y macOS conservan los botones y las convenciones de su escritorio.
