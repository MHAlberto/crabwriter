# De Poe Writer a CrabWriter

**12 de diciembre de 2026** · [Cabecera y ventana](CABECERA.md) · [Ruta de mejoras](ROADMAP.md) · [Resultados de las pruebas](VALIDATION.md)

Se examinaron ocho vídeos de la [página oficial de Poe](https://www.getpoe.com/#features). Poe Writer no estaba instalado en el equipo. Los quince fotogramas son referencias de esas demostraciones. Trece muestran la interfaz y dos son escenas promocionales. El tiempo de cada enlace permite localizar la toma en su fuente. Las capturas de CrabWriter proceden del recorrido visual nativo en Windows con un perfil temporal.

## Qué cambió al escribir

![Barra de CrabWriter sobre una selección del manuscrito](screenshots/seleccion.png)

La hoja conserva Lora y los grises de CrabWriter. El título y el recuento comparten la primera línea y el cuerpo queda libre de paneles. Seleccionar una frase muestra las herramientas junto a ella. La barra se puede fijar y el editor recuerda esa decisión. La presentación Markdown conserva los delimitadores en el texto editable.

| Fotograma oficial de Poe | Captura local de CrabWriter | Decisión y alcance |
| --- | --- | --- |
| [Editor oscuro · 0.5 s](https://www.getpoe.com/images/mp4/poe-themes.mp4#t=0.5) | [Ver captura](screenshots/oscuro.png) | Tema nocturno de tinta clara con la misma columna. |
| [Editor claro · 2.5 s](https://www.getpoe.com/images/mp4/poe-themes.mp4#t=2.5) | [Ver captura](screenshots/claro.png) | Título editable, contador y estado de guardado en el encabezado. |
| [Barra fija · 3.6 s](https://www.getpoe.com/images/mp4/poe-toolbar.mp4#t=3.6) | [Ver captura](screenshots/barra-fija.png) | Aa o Ctrl+Shift+K alternan la posición de las herramientas. |
| [Selección · 11 s](https://www.getpoe.com/images/mp4/poe-toolbar.mp4#t=11) | [Ver captura](screenshots/seleccion.png) | Barra de contraste invertido con los mismos comandos y atajos. |
| [Ajustes y foco · 4.8 s](https://www.getpoe.com/images/mp4/poe-focus-mode-crop.mp4#t=4.8) | [Ver captura](screenshots/apariencia.png) | Apariencia reúne tipografía, ancho, interlineado y atenuación. |
| [Concentración · 19.1 s](https://www.getpoe.com/images/mp4/poe-focus-mode-crop.mp4#t=19.1) | [Ver captura](screenshots/foco.png) | El párrafo activo destaca. En la captura se combinan foco, minimalismo y centrado. |
| [Archivo y recientes · 4.7 s](https://www.getpoe.com/images/mp4/projects.mp4#t=4.7) | [Ver captura](screenshots/menu.png) | El menú temporal deja visible el manuscrito y se cierra al pulsar fuera. |
| [Selector de proyecto · 7.7 s](https://www.getpoe.com/images/mp4/projects.mp4#t=7.7) | [Ver captura](screenshots/libro.png) | Lista de libros locales y formulario de creación. |
| [Capítulos · 14.6 s](https://www.getpoe.com/images/mp4/projects.mp4#t=14.6) | [Ver captura](screenshots/proyecto.png) | El panel separa lectura y organización de capítulos. |
| [Conteo del proyecto · 6.7 s](https://www.getpoe.com/images/mp4/calendar.mp4#t=6.7) | [Ver captura](screenshots/proyecto.png) | El total excluye títulos. Una lectura fallida deja el total incompleto. |
| [Calendario · 16.2 s](https://www.getpoe.com/images/mp4/calendar.mp4#t=16.2) | [Ver captura](screenshots/progreso.png) | Mes navegable y selección por fecha. La vista conserva los hitos. |
| [Diccionario y tesauro · 12 s](https://www.getpoe.com/images/mp4/dictionary.mp4#t=12) | — | El análisis local permite guardar vocabulario propio. Las definiciones y sinónimos automáticos quedan pendientes. |
| [Tema azul · 7.45 s](https://www.getpoe.com/images/mp4/poe-themes.mp4#t=7.45) | — | La gama visual de CrabWriter se mantiene en grises. |
| [Ambiente · 2.6 s](https://www.getpoe.com/images/mp4/ambient.mp4#t=2.6) | — | Escena promocional. El sonido ambiental está en el plan de mejoras. |
| [Narración · 6.2 s](https://www.getpoe.com/images/mp4/narrator2.mp4#t=6.2) | — | Escena promocional. La lectura en voz alta está pendiente. |

## Recorrido de CrabWriter

- [Menú de archivo](screenshots/menu.png) y [modos de escritura](screenshots/herramientas.png). El menú tiene dos columnas temporales. Usa Ctrl+M para abrirlo y Esc para volver al texto.
- [Configuración de apariencia](screenshots/apariencia.png) y [vista minimalista](screenshots/minimalista.png). La rueda del ratón desplaza el texto. Ctrl+Shift+M oculta los controles.
- [Barra fija](screenshots/barra-fija.png) y [presentación de Markdown](screenshots/markdown.png). Los iconos se dibujan con primitivas de egui.
- [Proyecto de prueba](screenshots/proyecto.png) y [calendario](screenshots/progreso.png). El proyecto de tres capítulos contiene 24 palabras. La sesión de 51 palabras del calendario corresponde al borrador usado en el paso anterior del recorrido.

Los originales de Poe y su índice se entregan localmente en `artifacts/poe/PoeWriter-referencias.zip`. Quedan fuera del repositorio y de los instaladores. La [decisión técnica](adr/0008-hoja.md) describe la implementación nativa.

## Sesiones de escritura en 0.3.5

Se contrastaron los tres fotogramas aportados con las secuencias locales extraídas de las demostraciones de concentración, calendario y proyectos. La comparación es visual.

- Al escribir en la hoja oscura de Poe disminuye el contraste de los controles. En CrabWriter el reloj se integra en la cabecera, se ilumina brevemente al pasar el puntero y respeta la ocultación en concentración. El cambio de intervalo deja libre el pie de la hoja.
- En la vista de mayo, Poe muestra las palabras de cada día. El calendario de CrabWriter ya lo hacía. Se agregó el tiempo activo del mes y del día, con una transición al pasar por las fechas. Se conservan los filtros por documento y proyecto.
- La lista de capítulos de Poe permite distinguir cuánto se escribió en cada uno. El reloj conserva por separado el tiempo y las palabras de cada documento al cambiar de capítulo. Los intervalos de Pomodoro siguen el ritmo de la ventana completa.

[Ver la sesión](screenshots/sesion.png) · [Ver el Pomodoro](screenshots/intervalo.png) · [Criterios de medición](adr/0014-tiempo.md)
