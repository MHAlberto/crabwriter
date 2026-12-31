# Ruta de mejoras de CrabWriter

**0.4.2** · Versión estable para Windows, Linux y macOS. Las fases siguientes se ordenan por riesgo para el manuscrito y por frecuencia de uso. No tienen fechas comprometidas.

La [versión 0.3.6](adr/0016-sesiones-y-novela.md) incorpora escenas, sinopsis, ayudas opcionales para escribir en español, comparación parcial y tiempos de redacción y edición. Queda por evaluar la precisión de los avisos con distintos estilos narrativos y el seguimiento de escenas cuando cambian de posición.

El [reloj por documento](adr/0014-tiempo.md) ya permite distinguir el tiempo activo del intervalo de concentración. La siguiente comprobación es medir el costo de los repintados con manuscritos extensos y validar los cambios de foco en los tres escritorios.

## Siguiente etapa de escritura

El [análisis de la 0.3](ESCRITURA-03.md) compara el editor con Writer, Typora, LanguageTool y Poe. Las prioridades inmediatas son probar el portapapeles en distintos escritorios, ampliar la validación con lectores de DOCX y EPUB, medir falsos positivos con textos de prueba y validar el aviso de capacidad con imágenes reales.

## Después de 0.4.0

### Interfaz · 0.4.1 y próximas actualizaciones

- [x] **Simplificar Exportar.** El documento y el proyecto comparten un diálogo con alcance, formato, acción principal y ajustes de página desplegables.
- [x] **Unificar los diálogos.** Comandos, Buscar y reemplazar, Tiempo, Compromiso, confirmación de salida y Exportar comparten el título, el marco y el cierre.
- [x] **Navegación y foco.** El menú compacto queda a la vista al desplazarse. El menú lateral identifica el foco de teclado y los avisos distinguen un guardado pendiente.
- [ ] **Unificar todas las ventanas.** Revisar los diálogos, paneles y menús con el mismo criterio de títulos, márgenes, tipografía, botones, estados de foco y mensajes de error. Mantener posiciones previsibles para volver, cancelar, cerrar y confirmar.
- [x] **Simplificar las tareas habituales.** Usar etiquetas breves en español de México, evitar controles duplicados y mostrar las opciones avanzadas cuando hagan falta. Conservar los atajos, el uso con teclado y la hoja como pantalla inicial.
- [ ] **Validar el diseño.** Probar exportar un capítulo y un libro, cambiar de formato y cancelar sin perder la selección. Revisar las demás ventanas con temas claro y oscuro, tamaño compacto y escala ampliada en Windows, Linux y macOS.

### Edición y compatibilidad

Los [formatos de salida](adr/0017-manuscrito-y-exportacion.md) y las [herramientas editoriales](adr/0018-edicion.md) ya forman parte de la aplicación.

1. Verificar documentos reales en Word, LibreOffice y lectores EPUB y ampliar la importación de imágenes, tablas, notas y numeración.
2. Evaluar perfiles personalizados y el intercambio bidireccional de revisiones con Word.
3. Mejorar la identidad de escenas tras divisiones complejas y su traslado entre capítulos.
4. Ampliar el reemplazo reversible a varios lotes y permitir comprobar el contexto de expresiones más largas.

## Qué cambió y cómo probarlo

1. **Ventana.** En Windows, prueba el título, el menú, Aa, el contador y los controles de ventana desde la misma fila. Arrastra el espacio vacío y haz doble clic para restaurar. La [cabecera](CABECERA.md) reduce el panel de 82 a 48 puntos y reemplaza el marco exterior. Linux y macOS conservan sus controles nativos.
2. **Concentración.** Activa la ocultación automática en Apariencia y después el foco en Escritura. Espera tres segundos y recupera la cabecera con Tab. La barra de formato se fija con Ctrl+Shift+K. [Comparación con Poe](POE_WRITER.md).
3. **Protección.** Al actualizar desde los esquemas 0 a 8 se respalda la base antes de la transacción. El cierre espera a que se libere el perfil. Un conflicto permite preservar los cambios en una copia. [Cómo recuperar el perfil](STORAGE.md).
4. **Libros.** Organiza capítulos, consulta la extensión y elige cuáles exportar. El recuento se reutiliza si la huella del contenido coincide. Todavía se lee el archivo para verificarlo. Una prueba cubre 100 capítulos, un cambio externo de la misma longitud y una exportación parcial tras reordenar.
5. **Actividad.** Abre el calendario con el contador. Fija metas diaria y semanal en Todo y filtra por fecha, documento o proyecto abierto. La actividad ordinaria se divide a medianoche. Un compromiso se atribuye al día en que termina.
6. **Distribución.** Cada plataforma tiene instalador, alternativa portátil y descargador de consola con verificación SHA-256. La [web](https://mhalberto.github.io/crabwriter/) muestra los tamaños publicados y capturas reales de la aplicación.

## Escritura narrativa en español

| En 0.2.0 | Mejora por validar |
| --- | --- |
| Convertir - y -- al comienzo de un parlamento con un comando deliberado | Conversión automática opcional con pruebas de listas Markdown, separadores, pegado e IME |
| Añadir rayas de inciso, «comillas», ¿preguntas?, ¡exclamaciones! y puntos suspensivos | Revisar las rayas de inciso y los signos desparejados mediante avisos que el autor pueda descartar |
| Usar el menú Escritura, la barra de formato y atajos reasignables | Validar los atajos con distribuciones físicas de teclado de México, España e internacional |
| Mantener una sola copia editable en Unicode | Verificar el resultado con diálogos largos en DOCX, EPUB y lectores independientes |

La [RAE](https://www.rae.es/dpd/raya) documenta cuándo unir la raya a la intervención y cómo puntuar los incisos. Las [comillas angulares](https://www.rae.es/dpd/comillas) y los [signos de apertura](https://www.rae.es/dpd/interrogaci%C3%B3n%20y%20exclamaci%C3%B3n) se insertan como caracteres del manuscrito.

## Avance en 0.2.0-dev

| Área | Disponible para probar | Validación pendiente |
| --- | --- | --- |
| Revisiones | Comparar por líneas, exportar otra copia y restaurar con confirmación | Comparación por palabras y por libro completo |
| Respaldos | Carpeta secundaria, detección de conflictos y copia cifrada .cw.age | Cuotas globales, disco lleno y restauración en otra máquina |
| Plan | Días elegidos y fecha de entrega en Proyectos, meta de hoy en Calendario | Semanas de vacaciones y calendario de excepciones |
| Corrección | F7 y Mayús+F7, contexto, omisiones editables, sugerencias por grupos y glosario propio | Medir el uso de memoria del diccionario y de los resultados en libros largos |
| Distribución | Asistente de Windows, instalación por usuario y selección de una versión anterior | Firma de Windows, notarización de macOS y validación en equipos limpios |

## Próximas entregas

| Prioridad | Qué falta y por qué | Criterio de aceptación |
| --- | --- | --- |
| P0 · Recuperación | Simular disco lleno, pérdida brusca de energía y corte entre el guardado del texto y el registro de actividad. | Reabrir en un perfil aislado, recuperar los manuscritos, contrastar las sesiones por identificador y documentar el intervalo en riesgo. |
| P0 · Ventana y accesibilidad | Validar el ajuste de ventanas de Windows 11, los teclados físicos, el lector de pantalla y los monitores con distinta escala. | Completar el recorrido sólo con teclado al 100, 150 y 200 %. Mover entre monitores, suspender y comprobar que se puede cerrar y volver a abrir sin perder posición ni texto. |
| P0 · Rendimiento | El [motor](PERFORMANCE.md) tarda 0.4507 ms en el percentil 95 de inserción con 100 000 palabras en el equipo de prueba. Falta medir la composición visual del documento. | Medir de pulsación a presentación en 10 000 y 100 000 palabras. Comparar una vista por bloques con la actual y conservar deshacer, desplazamiento y composición IME. |
| P1 · Edición | Separar la vista Markdown del texto editable para ocultar delimitadores sin perder selecciones. | Alternar vistas en texto con acentos descompuestos y emoji. Comparar bytes del archivo y posición del cursor antes y después. |
| P1 · Libros y actividad | Incorporar secciones y notas con un manifiesto versionado, lectura conjunta y gráficos de progreso. | Migrar el libro de 100 capítulos. Conservar el orden al exportar una selección, excluir notas privadas y contrastar los totales diarios con las sesiones. |
| P1 · Publicación | Verificar EPUB, DOCX y PDF en lectores independientes y probar instalación, actualización y desinstalación en sistemas limpios. | Ampliar las dos muestras que ya pasan EPUBCheck, inspeccionar estilos y metadatos y conservar el perfil al actualizar. Firmar los instaladores y notarizar macOS cuando estén disponibles las credenciales. |
| P2 · Español | Seleccionar fuentes con licencia de redistribución para definiciones y sinónimos de español de México. | Consultar flexiones sin conexión desde la selección, mostrar procedencia y volver al mismo cursor sin alterar el vocabulario personal. |
| P2 · Audio | Probar voces del sistema y sonidos de ambiente autorizados, con silencio inicial. | Iniciar, detener, reanudar y ajustar volumen sin conexión. Comunicar cuándo no hay voces instaladas. |

## Alcance histórico por versión antes de 0.2.0-dev

La numeración describe las metas del producto. Sólo se entrega 0.1.0-dev, con recorridos experimentales de etapas posteriores.

| Etapa | Funciona en esta entrega | Trabajo abierto y motivo |
| --- | --- | --- |
| 0.1 Fundamentos | Editor, barra contextual y fija, título, Lora, temas, búsqueda, historial, conteo, autoguardado y recuperación básica | Falta validar sesiones largas, IME físico, fuentes de sistema como Georgia, selección múltiple y navegación por grafemas en todas las distribuciones. El widget actual compone todo el texto. |
| 0.2 Concentración | Foco, minimalismo, centrado, lectura, borrador, pantalla completa y reasignación parcial | La cabecera puede ocultarse en foco. Faltan escritura sólo hacia adelante, vista Markdown completa, comparación y anotaciones. La proyección actual mantiene delimitadores. |
| 0.3 Compromiso | Metas combinadas, contador por origen, plazo, salida y registro por sesión | Estricto e inmersivo comparten adaptación. Faltan confirmación efectiva de capacidades del SO, restauración ante monitores desconectados y suspensión real, y pruebas prolongadas. |
| 0.4 Biblioteca | Recientes, favoritos, archivado reversible, búsqueda por nombre, libros con meta y recuentos, capítulos ordenables, .cw y exportación parcial | Catálogo por ruta, sin seguimiento de renombres externos, carpetas arbitrarias, papelera, diarios tipados, partes, notas, drag and drop, vista integral o historial de revisiones por libro. El manifiesto requiere ampliar el esquema. |
| 0.5 Actividad | Metas diarias y semanales, calendario mensual con filtros de día y obra, totales, minutos activos, rachas e hitos derivados | Hay un gráfico de 14 días. Faltan comparaciones anuales e hitos literarios. No hay diario conjunto para actividad y contenido. |
| 0.6 Español | Frecuencias, TTR, MATTR, vocabulario, apariciones, 11 retos y comparación opcional con lista propia | Ortografía es_MX local con sugerencias y corrección en la hoja. Faltan sinónimos y definiciones externas. Faltan fuentes aprobadas y validación lingüística de legibilidad, conectores, puntuación y sugerencias. |
| 0.7 Publicación | Markdown, TXT, fuente Typst, PDF con compilador local, DOCX y EPUB básicos | Hay portadilla, tamaños y márgenes en PDF y Typst. Se añadieron estilos y metadatos para DOCX y EPUB en desarrollo. Queda revisar las salidas en lectores y procesadores reales, además de evaluar notas y matemáticas. |
| 0.8 Refinamiento | Revisiones locales, modos combinables y cuatro familias con tamaño, interlineado y ancho configurables | Sonido, voz, traducciones, accesibilidad verificada, historial avanzado, cuotas globales y recuperación ante caída del dispositivo requieren más adaptadores y pruebas. |
| 0.9 Estabilización | Pruebas en GitHub Actions para tres sistemas, auditoría de dependencias con cargo-deny y empaquetado automatizado | Faltan validación en hardware de referencia y pruebas de uso prolongado. Windows 10 y 11 por separado siguen pendientes. |
| 1.0 | Sin publicación | Requiere cerrar las brechas anteriores, firmar, aprobar licencias y verificar distribución y uso prolongado. |
