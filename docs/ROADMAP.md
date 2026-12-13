# Ruta de mejoras de CrabWriter

12 de diciembre de 2026 · **0.1.2-dev**, preliminar para Windows x64, Ubuntu 24.04 x64 y macOS universal. Las fases siguientes se ordenan por riesgo para el manuscrito y por frecuencia de uso. No tienen fechas comprometidas.

## Qué cambió y cómo probarlo

1. **Ventana.** En Windows, prueba el título, el menú, Aa, el contador y los controles de ventana desde la misma fila. Arrastra el espacio vacío y haz doble clic para restaurar. La [cabecera](CABECERA.md) reduce el panel de 82 a 48 puntos y reemplaza el marco exterior. Linux y macOS conservan sus controles nativos.
2. **Concentración.** Activa la ocultación automática en Apariencia y después el foco en Escritura. Espera tres segundos y recupera la cabecera con Tab. La barra de formato se fija con Ctrl+Shift+K. [Comparación con Poe](POE_WRITER.md).
3. **Protección.** Al actualizar desde los esquemas 0 a 3 se respalda la base antes de la transacción. El cierre espera a que se libere el perfil. Un conflicto permite preservar los cambios en una copia. [Cómo recuperar el perfil](STORAGE.md).
4. **Libros.** Organiza capítulos, consulta la extensión y elige cuáles exportar. El recuento se reutiliza si la huella del contenido coincide. Todavía se lee el archivo para verificarlo. Una prueba cubre 100 capítulos, un cambio externo de la misma longitud y una exportación parcial tras reordenar.
5. **Actividad.** Abre el calendario con el contador. Fija metas diaria y semanal en Todo y filtra por fecha, documento o proyecto abierto. La actividad ordinaria se divide a medianoche. Un compromiso se atribuye al día en que termina.
6. **Distribución.** Cada plataforma tiene instalador, alternativa portátil y descargador de consola con verificación SHA-256. La [web](https://mhalberto.github.io/crabwriter/) muestra los tamaños publicados y capturas reales de la aplicación.

## Qué conviene mejorar después de 0.1.2

1. **Comparar antes de restaurar.** Hoy Revisiones permite elegir una fecha sin previsualizar los cambios. [Scrivener compara instantáneas](https://www.literatureandlatte.com/blog/how-to-manage-compare-and-restore-snapshots-in-your-scrivener-projects). Para CrabWriter, mostrar las líneas añadidas y retiradas junto al texto actual y permitir recuperar una copia separada. Verificar con un capítulo que contenga ñ descompuesta y otro editado fuera de la app.
2. **Respaldar fuera del disco de trabajo.** Las copias junto a la instalación comparten el riesgo de fallo del disco. Tomar como referencia la [guía de respaldos de Scrivener](https://www.literatureandlatte.com/blog/how-to-back-up-your-scrivener-projects). Permitir elegir una segunda carpeta local, limitar las copias por espacio y ensayar una restauración en un perfil vacío.
3. **Planificar por fecha de entrega.** [Ulysses permite elegir días de escritura y fecha límite](https://help.ulysses.app/en_US/the-dashboard/goals). En Proyectos, repartir las palabras que faltan entre los días seleccionados y mostrar la meta de hoy en Calendario. Cubrir días de descanso, plazos vencidos y metas cumplidas sin modificar el historial.
4. **Recorrer la ortografía con teclado.** Agregar siguiente y anterior, contexto por aparición y una lista editable de omisiones. Verificar 100 000 palabras, IME, acentos combinados, temas claro y oscuro y el retorno a la posición después de Deshacer.
5. **Verificar el origen de los paquetes.** Priorizar firma de Windows, notarización de macOS y manifiesto firmado para los tres sistemas. Probar en una máquina limpia tanto el rechazo de una firma inválida como la actualización conservando un proyecto y su cursor.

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

## Alcance por versión

La numeración describe las metas del producto. Sólo se entrega 0.1.0-dev, con recorridos experimentales de etapas posteriores.

| Etapa | Funciona en esta entrega | Trabajo abierto y motivo |
| --- | --- | --- |
| 0.1 Fundamentos | Editor, barra contextual y fija, título, Lora, temas, búsqueda, historial, conteo, autoguardado y recuperación básica | Falta validar sesiones largas, IME físico, fuentes de sistema como Georgia, selección múltiple y navegación por grafemas en todas las distribuciones. El widget actual compone todo el texto. |
| 0.2 Concentración | Foco, minimalismo, centrado, lectura, borrador, pantalla completa y reasignación parcial | La cabecera puede ocultarse en foco. Faltan escritura sólo hacia adelante, vista Markdown completa, comparación y anotaciones. La proyección actual mantiene delimitadores. |
| 0.3 Compromiso | Metas combinadas, contador por origen, plazo, salida y registro por sesión | Estricto e inmersivo comparten adaptación. Faltan confirmación efectiva de capacidades del SO, restauración ante monitores desconectados y suspensión real, y pruebas prolongadas. |
| 0.4 Biblioteca | Recientes, favoritos, archivado reversible, búsqueda por nombre, libros con meta y recuentos, capítulos ordenables, .cw y exportación parcial | Catálogo por ruta, sin seguimiento de renombres externos, carpetas arbitrarias, papelera, diarios tipados, partes, notas, drag and drop, vista integral o historial de revisiones por libro. El manifiesto requiere ampliar el esquema. |
| 0.5 Actividad | Metas diarias y semanales, calendario mensual con filtros de día y obra, totales, minutos activos, rachas e hitos derivados | Hay un gráfico de 14 días. Faltan comparaciones anuales e hitos literarios. No hay diario conjunto para actividad y contenido. |
| 0.6 Español | Frecuencias, TTR, MATTR, vocabulario, apariciones, 11 retos y comparación opcional con lista propia | Ortografía es_MX local con sugerencias y corrección en la hoja. Faltan sinónimos y definiciones externas. Faltan fuentes aprobadas y validación lingüística de legibilidad, conectores, puntuación y sugerencias. |
| 0.7 Publicación | Markdown, TXT, fuente Typst, PDF con compilador local, DOCX y EPUB básicos | La plantilla actual es A5 con Lora, numeración e índice para varios capítulos. Quedan portada, metadatos de autor, tamaños, márgenes, notas y matemáticas. Dos muestras pasan EPUBCheck. Falta revisión en lectores y procesadores reales. |
| 0.8 Refinamiento | Revisiones locales, modos combinables y cuatro familias con tamaño, interlineado y ancho configurables | Sonido, voz, traducciones, accesibilidad verificada, historial avanzado, cuotas globales y recuperación ante caída del dispositivo requieren más adaptadores y pruebas. |
| 0.9 Estabilización | Pruebas en GitHub Actions para tres sistemas, auditoría de dependencias con cargo-deny y empaquetado automatizado | Faltan validación en hardware de referencia y pruebas de uso prolongado. Windows 10 y 11 por separado siguen pendientes. |
| 1.0 | Sin publicación | Requiere cerrar las brechas anteriores, firmar, aprobar licencias y verificar distribución y uso prolongado. |
