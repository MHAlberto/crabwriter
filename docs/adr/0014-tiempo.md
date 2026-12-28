# ADR 0014 · Tiempo de escritura y Pomodoro

Aceptado para 0.3.5. Complementa los ADR 0006, 0009 y 0012.

## Dos medidas de tiempo

La sesión del documento empieza con una edición. Cada cambio vuelve a abrir un tramo medido con Instant. El tramo admite una pausa para pensar de hasta el límite de inactividad de Apariencia, 60 segundos inicialmente. Termina al perder el foco de la ventana, dejar la hoja, activar Lectura o alcanzar ese límite. Una nueva edición reanuda la cuenta. Es una estimación del tiempo activo, que puede incluir lectura y corrección.

Los tramos se consolidan al registrar actividad. El historial conserva segundos enteros y el reloj mantiene las fracciones en memoria. La suma de texto escrito usa el contador del editor, que distingue el pegado. Consultar estadísticas, cambiar de capítulo y volver o pasar la medianoche conserva la suma por identificador de documento mientras el proceso siga abierto. Nueva sesión registra el tramo pendiente y descarta el acumulado local del documento. El cierre normal conserva la actividad y descarta estos acumulados. Los registros antiguos conservan su método de cálculo, basado en intervalos entre ediciones.

El Pomodoro es opcional y abarca la ventana. Conserva las dos duraciones al iniciarlo, incluso al cambiar de capítulo. La pausa manual congela el tiempo pendiente y excluye del resumen del intervalo lo escrito en pausa. El reloj del documento sigue siendo independiente. Al terminar se restaura la concentración anterior y el descanso parte del plazo de escritura. Un repintado tardío puede terminar ambas fases. El compromiso conserva sus salidas y sus propios límites.

## Interfaz y datos

El reloj comparte la cabecera con el recuento. Con poco ancho se muestra el icono y el detalle queda disponible en Escritura. Minimalista y la ocultación de cabecera mantienen la hoja despejada. El comando predeterminado Ctrl+T queda libre si el perfil ya lo asignó. El anillo y el cambio de fase son silenciosos. Los sonidos ambientales requieren una acción aparte.

Se reutilizan los registros y las preferencias del esquema 7. La vista filtra los registros del calendario por alcance antes de sumar los segundos. No se guardan pulsaciones, eventos de foco ni títulos en el reloj. Sin nuevas dependencias, archivos, permisos de sistema ni servicios de red.
