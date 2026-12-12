# Roadmap de mejoras de CrabWriter

Actualizado el 12 de diciembre de 2026. La versión disponible es **0.1.0-dev para Windows x64**. La prioridad indica el orden de trabajo propuesto. Las fases siguientes aún no tienen fecha de entrega.

## Lo que ya se puede probar

Abre [la comparación visual](POE_WRITER.md) y repite este recorrido con un borrador.

1. Escribe un párrafo y selecciona una frase. Usa la barra contextual y deshaz con Ctrl+Z. Fija la barra con Ctrl+Shift+K.
2. Abre Ctrl+M. En Apariencia cambia la columna, el tamaño y el interlineado. En Escritura combina concentración y máquina de escribir. Esc devuelve la hoja normal.
3. En Proyectos añade dos capítulos. El total suma los cuerpos y la meta del libro aparece junto al recuento. Organizar permite ordenar, marcar y seleccionar para exportar.
4. Pulsa el contador superior. Cambia el mes y elige una fecha para revisar sus sesiones. El calendario registra actividad de escritura, que puede diferir del total actual del archivo.

## Orden de trabajo propuesto

| Prioridad | Mejora y motivo | Criterio para darla por terminada |
| --- | --- | --- |
| P0 · 1 | Proteger el trabajo al actualizar y al cerrar. El nuevo perfil incorpora medidas de texto y la preferencia de barra. | Crear una copia recuperable antes de migrar. Simular disco lleno, cierre entre escrituras y fallo de permisos. Reabrir el perfil anterior con la copia y verificar manuscritos, cursor y sesiones. |
| P0 · 2 | Asegurar escritura fluida y acceso por teclado. El editor recompone todo el documento y la barra puede cubrir el renglón anterior. | Medir latencias p50 y p95 de edición, selección y formato con 10 000 y 100 000 palabras. Publicar equipo y resultados. Recorrer todos los controles con teclado, probar IME físico, lector de pantalla y escalas de 100, 150 y 200 %. |
| P1 · 3 | Afinar concentración y formato. Permitir ocultar la cabecera por inactividad y elegir si se muestran los delimitadores. | Restaurar controles al mover el puntero o pulsar Esc. Mantener las salidas de compromiso. Alternar fuente y vista estilizada sin modificar el archivo ni desplazar la selección en texto con tildes y emoji. |
| P1 · 4 | Mejorar la gestión de libros largos. Añadir secciones, notas, vista conjunta y recuento en caché por capítulo. | Abrir un libro de 100 capítulos, editar uno, reordenar y exportar una parte. Verificar orden, identidad y recuento frente a los archivos. Invalidar la caché si un archivo cambia o desaparece. |
| P1 · 5 | Completar el calendario con metas diarias y semanales, actividad por libro y división de sesiones a medianoche. | Una sesión que cruza el cambio de mes aparece en ambos días. La suma de palabras coincide con el historial sin duplicados tras reabrir. Se distingue escritura, pegado y texto conservado. |
| P2 · 6 | Ampliar la consulta de palabras desde la selección con definiciones y sinónimos es-MX. | Aprobar una fuente redistribuible, documentar autoría y licencia, consultar flexiones sin conexión y volver al mismo cursor. Conservar el vocabulario personal por separado. |
| P2 · 7 | Probar lectura en voz alta y ambiente opcional. Las demostraciones de Poe sólo permiten confirmar la promoción de estas funciones. | Usar voces locales disponibles y audio autorizado. Detener, reanudar y ajustar volumen sin red. Mantener silencio inicial y ocultar la acción si falta el recurso. |
| P2 · 8 | Cerrar publicación y distribución. | Verificar EPUBCheck, lectores, estilos PDF y DOCX. Ejecutar CI y pruebas en equipos limpios antes de firmar los paquetes. |

Las mejoras de interfaz y vocabulario se pueden desarrollar en paralelo después de estabilizar el editor. La caché por capítulo necesita una estrategia de invalidación antes de alimentar estadísticas por libro. Las pruebas de voz dependen de adaptadores locales y de las licencias de audio.

## Alcance por versión

La numeración describe las metas del producto. Sólo se entrega 0.1.0-dev, con recorridos experimentales de etapas posteriores.

| Etapa | Funciona en esta entrega | Trabajo abierto y motivo |
| --- | --- | --- |
| 0.1 Fundamentos | Editor, barra contextual y fija, título, Lora, temas, búsqueda, historial, conteo, autoguardado y recuperación básica | Falta validar sesiones largas, IME físico, fuentes de sistema como Georgia, selección múltiple y navegación por grafemas en todas las distribuciones. El widget actual compone todo el texto. |
| 0.2 Concentración | Foco, minimalismo, centrado, lectura, borrador, pantalla completa y reasignación parcial | Faltan ocultación automática, escritura sólo hacia adelante, vista Markdown completa, comparación y anotaciones. La proyección actual mantiene delimitadores. |
| 0.3 Compromiso | Metas combinadas, contador por origen, plazo, salida y registro por sesión | Estricto e inmersivo comparten adaptación. Faltan confirmación efectiva de capacidades del SO, restauración ante monitores desconectados y suspensión real, y pruebas prolongadas. |
| 0.4 Biblioteca | Recientes, favoritos, archivado reversible, búsqueda por nombre, libros con meta y recuentos, capítulos ordenables y exportación parcial | Catálogo por ruta, sin seguimiento de renombres externos, carpetas arbitrarias, papelera, diarios tipados, partes, notas, drag and drop, vista integral o historial por libro. El manifiesto requiere ampliar el esquema. |
| 0.5 Actividad | Días, calendario mensual navegable con filtro de sesiones por día, totales, minutos activos, rachas e hitos derivados | Falta cortar sesiones en medianoche, completar metas diarias y semanales, gráficos históricos e hitos literarios. No hay diario conjunto para actividad y contenido. |
| 0.6 Español | Frecuencias, TTR, MATTR, vocabulario, apariciones, 11 retos y comparación opcional con lista propia | Sin léxico es-MX redistribuido, conjugaciones, sinónimos ni definiciones externas. Faltan fuentes aprobadas y validación lingüística de legibilidad, conectores, puntuación y sugerencias. |
| 0.7 Publicación | Markdown, TXT, fuente Typst, PDF con compilador local, DOCX y EPUB básicos | La plantilla actual es A5 con Lora, numeración e índice para varios capítulos. Quedan portada, metadatos de autor, tamaños, márgenes, notas y matemáticas. Faltan EPUBCheck y revisión en lectores y procesadores reales. |
| 0.8 Refinamiento | Revisiones locales, modos combinables y cuatro familias con tamaño, interlineado y ancho configurables | Sonido, voz, traducciones, accesibilidad verificada, historial avanzado, cuotas globales y recuperación ante caída del dispositivo requieren más adaptadores y pruebas. |
| 0.9 Estabilización | CI escrita y empaquetado local de Windows x64 | Faltan CI ejecutada, auditorías, hardware de referencia y pruebas e instaladores de Linux y macOS. Windows 10 y 11 por separado siguen pendientes. |
| 1.0 | Sin publicación | Requiere cerrar las brechas anteriores, firmar, aprobar licencias y verificar distribución y uso prolongado. |
