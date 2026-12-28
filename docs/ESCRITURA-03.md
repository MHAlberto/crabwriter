# Escribir en CrabWriter 0.3

## Diagnóstico

La versión anterior aplicaba a cada fila la altura del interlineado. Una línea ajustada al ancho y un parlamento nuevo quedaban a la misma distancia. Para distinguir parlamentos había que intercalar líneas vacías. Esa solución modificaba el manuscrito, los recuentos y las exportaciones. Además, el análisis agrupaba las líneas consecutivas en un solo párrafo, aunque el comando de diálogo actuaba sobre una sola línea.

En la configuración inicial de 20 puntos, el interlineado de 165 % da 33 puntos. La nueva separación de 65 % añade 13 puntos tras Enter. Así, dos líneas de la misma frase quedan a 33 puntos y dos parlamentos a 46. Una línea vacía conserva la pausa mayor. Es un ajuste de presentación. Markdown externo puede tratar un salto sencillo como continuación del párrafo.

## Comparación de proyectos

Se revisó la documentación de los proyectos y el código local de CrabWriter. Las referencias externas describen comportamientos, sin mediciones comparativas de rendimiento ni de precisión.

| Proyecto | Qué aporta | Decisión en CrabWriter |
| --- | --- | --- |
| [LibreOffice Writer](https://help.libreoffice.org/latest/es/text/shared/01/sidebar_paragraph_panel.html) | Controles independientes de espacio entre párrafos e interlineado. | Separar ambos ajustes en Apariencia, con una muestra de diálogo. El valor se guarda con la vista. |
| [Typora](https://support.typora.io/Images/) | Permite elegir qué pasa con los recursos al pegar y guardar copias en una carpeta. | Incluir cada PNG dentro del archivo permite mover un libro y sus ilustraciones juntos. La contrapartida es el crecimiento del archivo y sus respaldos. |
| [LanguageTool](https://dev.languagetool.org/development-overview) | Reglas basadas en patrones de palabras, sugerencias y excepciones. | Complementar el diccionario con reglas locales explicables. Conservar la decisión del autor ante una ambigüedad y probar también ejemplos correctos. |
| [Poe Writer](POE_WRITER.md) | El recorrido de referencia muestra una columna continua y controles que se apartan al escribir. | Mantener una sola hoja y aplazar las marcas durante la concentración. |

## Qué revisar en el flujo de trabajo

1. **Escribir y leer.** En [Apariencia](screenshots/apariencia-noche.png), cambia la separación y compara dos párrafos con un texto que se ajusta al ancho. La fuente Markdown debe permanecer idéntica.
2. **Ilustrar.** Al pegar, el editor recibe un PNG local, muestra la [vista de la imagen](screenshots/ilustracion.png) y conserva el texto alternativo. Una selección o revisión distinta al recibir la imagen cancela la operación. Los identificadores quedan fuera de las metas de palabras.
3. **Revisar.** En la [hoja](screenshots/contexto.png) aparecen «arbol» en rojo y «Tu eres» en amarillo. Se prueban también «Tu libro», «El libro» y repeticiones expresivas. La revisión distingue algunos contextos frecuentes. Puede equivocarse con ironía, citas, variantes regionales y nombres propios. No se envía el manuscrito a un servicio ni se genera prosa.
4. **Concentrarse.** [Compromiso](screenshots/compromiso-noche.png) muestra el plazo antes de empezar, permite omitir una meta con cero y explica qué ocurre al cambiar de ventana. Se conservan F12 y la salida por pérdida de foco.
5. **Guardar y compartir.** La migración respalda el perfil. Los libros ilustrados requieren vigilar el límite común. La conservación de datos en revisiones antiguas debe tenerse en cuenta al compartir una carpeta.

## Siguientes pruebas prioritarias

- Probar capturas, navegadores y aplicaciones que publican varios formatos de portapapeles en Windows, macOS, X11 y Wayland. Registrar solo el formato y resultado con imágenes de prueba.
- Medir aciertos y falsas alarmas por regla con un corpus de prueba de español mexicano. Evaluar memoria y latencia antes de integrar un modelo mayor. No se ha medido una mejora porcentual de precisión.
- Mostrar el espacio disponible del libro al insertar una imagen, permitir redimensionarla y verificar lectores de EPUB, Word y LibreOffice con imágenes transparentes.
- Medir el tiempo de dibujo al desplazar manuscritos largos y comprobar navegación por teclado y lectores de pantalla en los tres paneles.

[Decisión técnica y límites](adr/0013-escritura.md) · [Validación](VALIDATION.md) · [Ruta de mejoras](ROADMAP.md)
