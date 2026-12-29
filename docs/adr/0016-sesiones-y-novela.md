# 0016 · Actividad, comparación y organización de la novela

Aceptado para 0.3.6. Amplía los ADR 0013, 0014 y 0015.

## Persistencia

Una sesión tiene un UUID estable. Consultar informes envía un corte acumulado y conserva la sesión. Durante la escritura normal se solicita otro corte tras 45 segundos si hubo ediciones y la hoja está guardada. El cambio de documento, día o intervalo cierra el tramo. La edición de madrugada durante un compromiso se atribuye al día en que termina. El lector continuo pausa el tiempo activo.

La base redb pasa a esquema 8. Se respalda la versión previa bajo el bloqueo del perfil. La validación del catálogo y la migración comparten una transacción. Cada registro incorpora un detalle opcional con secuencia, segundos locales de inicio y fin, variación neta, reducciones del recuento, tiempo de edición, segundos por posición de escena y Pomodoros. La secuencia cero representa datos anteriores. Se reemplaza una fila solo si el documento coincide y la secuencia aumenta. La interfaz conserva el registro más reciente en memoria hasta recibir su confirmación y ofrece reintento si falla. El cierre normal espera esa confirmación. Un cierre forzado aún puede perder actividad sin confirmar.

Se estima edición tras borrar, sustituir o insertar antes del final. El tiempo de lectura y de inactividad prolongada se excluye del tiempo activo. El cambio neto incluye pegar y deshacer. El CSV contiene fecha, UUID de documento y cifras, sin texto ni títulos. Los cálculos se reutilizan mientras coincidan fecha, documento, libro, alcance y lista cargada.

## Trabajos

El trabajador de almacenamiento sigue siendo el único dueño del perfil y prepara las instantáneas. Análisis y exportación tienen cada uno un trabajador con espacio para dos peticiones en espera. Los resultados llevan la generación y revisión de origen. El autoguardado puede continuar durante el análisis, la elección del destino de exportación y la generación del archivo. La lectura y preparación de capítulos todavía usan el trabajador de almacenamiento.

## Manuscrito

Las escenas son bloques separados por una línea de tres asteriscos. Se conservan en Markdown y en las exportaciones. El historial de tiempos usa la posición en que se escribió cada escena. Reordenar no reasigna minutos históricos. La sinopsis, las fichas y el estado se guardan como metadatos del proyecto .cw versión 2 y quedan fuera del texto exportado. Quien recibe el archivo .cw recibe también esas fichas. La lectura continua muestra el texto de los capítulos, con un límite conjunto de 16 MiB.

Las revisiones con nombre tienen una etiqueta local de hasta 42 caracteres en el nombre del archivo. Las favoritas terminan en .pin.md y no se rotan. La comparación en columnas muestra hasta 80 bloques con 256 KiB de cambios y comparte el presupuesto de 400 ms. Las diferencias extensas pueden agruparse o quedar fuera de la muestra. Al comparar con la hoja, aceptar marca el bloque en la vista actual y rechazar lo recupera en el editor. Tras recuperar se recalcula la comparación. Restaurar una versión completa incluye el título en el grupo de deshacer. Se preserva un título modificado posteriormente.

Las reglas en español funcionan sin conexión. La detección de repeticiones, redundancias, muletillas, oraciones extensas y cambios de tiempo verbal usa patrones acotados y puede equivocarse. Los avisos de estilo no sustituyen texto. No hay nuevas dependencias, permisos globales ni servicios.
