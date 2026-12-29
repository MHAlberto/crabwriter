# Arquitectura de CrabWriter

Monolito modular, siete crates de aplicación y una herramienta xtask. Grafo interno verificado mediante cargo metadata. Los enlaces a bibliotecas de terceros se omiten.

```text
desktop     -> application, core, editor, runtime
runtime     -> application, core, language, storage
language    -> application
storage     -> application, core, editor
application -> core
editor      -> sin dependencias internas
core        -> sin dependencias internas
xtask       -> sin dependencias internas
```

El [ADR 0013](adr/0013-escritura.md) describe los cambios de la 0.3. Las instantáneas contienen el documento y su vista. El trabajador calcula la extensión del texto al guardarlo. Los contadores de sesión se envían con el registro de actividad.

## Responsabilidades

El dominio conserva identificadores, título, convenciones de Markdown, capítulos, compromisos y resúmenes de actividad. El motor de edición posee el cuerpo y los deltas reversibles. La capa de aplicación define el estado de sincronización, las instantáneas y los mensajes. Los mensajes llevan documento, revisión y generación. Una confirmación anterior sólo avanza hasta la revisión persistida.

Desktop transforma eventos en acciones y dibuja el estado. Una selección está en escalares. El adaptador TextBuffer entrega las modificaciones al motor. Las acciones de archivo producen tareas que runtime recibe mediante sync_channel con cuatro posiciones en cada dirección. El trabajador serializa operaciones sobre Store y solicita un repintado al responder. El cierre normal espera el guardado, el registro de actividad y la posición. Las respuestas de aperturas anteriores se descartan por generación. El análisis se aplica sólo a la revisión actual.

Runtime aloja diálogos, publicación y la coordinación de lenguaje y almacenamiento. El análisis y la exportación tienen trabajadores separados con colas de dos tareas cada uno. La preparación de capítulos, la búsqueda global y las copias externas todavía ocupan el trabajador de almacenamiento y pueden demorar el autoguardado. Falta cancelación intermedia. Los adaptadores de ventana son llamadas de escritorio sobre ViewportCommand. Estos dos límites aún no requieren un SDK de plataforma ni complementos.

## Dependencias

- eframe y egui 0.36.2, MIT o Apache-2.0. Ventana, entrada, portapapeles, IME y dibujo con Glow. Se usan controladores gráficos y APIs nativas. rfd 0.17.2 utiliza los diálogos del sistema y en Linux el portal de escritorio. El runtime de la aplicación usa hilos de std.
- unicode-segmentation, uuid, Jiff y serde cubren segmentación, identidad, tiempo civil y esquemas. Instantes monotónicos para duraciones. serde_json y toml para valores y manifiestos.
- redb 5.0.1 como único motor local. tempfile aporta creación exclusiva y persistencia. sha2 comprueba el contenido. directories resuelve el perfil y thiserror describe fallos.
- zip 9.9.0 escribe contenedores almacenados sin compresión. Typst es un proceso opcional para PDF. NSIS se usa sólo al empaquetar. proptest genera casos de prueba e image se activa para capturas.
- [Lora](https://github.com/google/fonts/tree/main/ofl/lora), [Literata](https://github.com/google/fonts/tree/main/ofl/literata), [EB Garamond](https://github.com/google/fonts/tree/main/ofl/ebgaramond) e [IBM Plex Mono](https://github.com/google/fonts/tree/main/ofl/ibmplexmono) se incluyen bajo SIL OFL. Mantener los avisos junto a cada recurso.

El binario descargar de xtask es independiente y sólo se distribuye vinculado a la huella del instalador. Usa curl del sistema con HTTPS para descargar un archivo temporal y lo conserva si la huella coincide y el destino es nuevo. El editor no lo arranca. El icono de marca se creó con ImageGen para CrabWriter y se empaqueta como PNG, ICO e ICNS.

El [ADR 0010](adr/0010-proyectos.md) describe la biblioteca, la reubicación de datos y el formato .cw. La lectura y escritura de contenedores, los recuentos de capítulos y la copia del perfil pertenecen al trabajador. El análisis usa unicode-segmentation y el formato reutiliza serde_json. La interfaz recibe instantáneas tipadas por los canales acotados existentes.

Véanse [informe inicial](INFORME_INICIAL.md), [decisiones](adr/0001-interfaz.md), [contrato del editor](EDITOR.md) y [persistencia](STORAGE.md).

El [ADR 0011](adr/0011-menu.md) documenta el menú, la revisión en español de México y la actualización manual. La consulta del léxico pasa por Store. La comprobación y la actualización tienen cada una un trabajo independiente con un canal de respuesta único de capacidad uno. Las sugerencias quedan ligadas al documento, la generación y la revisión. El actualizador entrega el instalador a main después de completar el cierre.

## Estudio y recuperación

El [ADR 0012](adr/0012-estudio.md) describe el esquema 6, la evolución de .cw, la revisión por grupos y el ciclo de vida de respaldos, temporizador y audio.

Dependencias de crates.io fijadas en Cargo.lock, con sus versiones y licencias en THIRD_PARTY.txt al empaquetar.

- [age 0.13.0](https://github.com/str4d/rage), MIT o Apache-2.0, para copias protegidas con contraseña. Cargo.lock incluye [curve25519-dalek 5.1.0](https://github.com/dalek-cryptography/curve25519-dalek), BSD-3-Clause, que incorpora la corrección de [RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620.html). [zeroize 1.9.2](https://github.com/RustCrypto/utils), MIT o Apache-2.0, limita la permanencia de la contraseña en el trabajador. No se garantiza el borrado de toda copia en memoria.
- [similar 2.7.0](https://github.com/mitsuhiko/similar), Apache-2.0, compara líneas con un presupuesto de 400 ms.
- [image 0.25.10](https://github.com/image-rs/image), MIT o Apache-2.0, decodifica portadas PNG y JPEG a 120 × 160 con límites de 8192 píxeles por lado y 128 MiB de asignación del decodificador. Las definiciones y las ondas de audio son propias.

El [ADR 0014](adr/0014-tiempo.md) describe el reloj por documento y el temporizador de la ventana. Desktop calcula los tramos de actividad. El [ADR 0016](adr/0016-sesiones-y-novela.md) documenta el esquema 8, la confirmación de actividad, las colas de análisis y exportación, las escenas y la restauración parcial.

El [ADR 0015](adr/0015-revisiones.md) describe los puntos de revisión manuales y la comparación por palabras. El trabajador de almacenamiento calcula los fragmentos con similar y unicode-segmentation.

El [ADR 0017](adr/0017-manuscrito-y-exportacion.md) documenta la conversión editorial, la capacidad y el mapeo de coincidencias al original. Editor y lenguaje comparten [unicode-normalization 0.1.26](https://github.com/unicode-rs/unicode-normalization), con licencia MIT o Apache-2.0 y Unicode-3.0. NFC se usa para comparar texto sin alterar la ortografía, las marcas ni las posiciones del manuscrito. La variante cursiva del PDF usa Libertinus Serif incluida en el compilador externo Typst.

El [ADR 0018](adr/0018-edicion.md) describe la migración al esquema 9, la importación sin modificar originales, el tablero de escenas, las decisiones locales, el reemplazo por libro y la vista previa. El lector de Word emplea [roxmltree 0.21.3](https://github.com/RazrFalcon/roxmltree) de crates.io, MIT o Apache-2.0, sin DTD y con límites de tamaño y nodos. El lector ZIP existente habilita Deflate con flate2 y zlib-rs. Los archivos exportados siguen usando entradas almacenadas.
