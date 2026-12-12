# Validación · 12 de diciembre de 2026

Entorno local Windows x64, toolchain Rust 1.96.0 MSVC y Typst 0.15.1. Compilación 0.1.0-dev sin publicar. Los números corresponden a esta entrega.

## Resultados

| Comprobación | Evidencia |
| --- | --- |
| cargo metadata --format-version 1 --locked --offline | Siete crates de producto y xtask. Grafo en ARCHITECTURE.md |
| cargo xtask verify | Formato, Clippy con -D warnings, 25 pruebas normales, release y documentación sin dependencias correctos |
| cargo clippy --workspace --all-features --all-targets --locked --offline -- -D warnings | Correcto también con recorrido gráfico |
| cargo test --workspace --offline --locked -- --include-ignored | 26 pruebas correctas, cero fallos, incluida compilación PDF real |
| cargo run --features visual-smoke --locked -- --visual-smoke | Ventana nativa con perfil temporal. 22 capturas en artifacts/ |
| cargo xtask installer | ZIP e instalador NSIS 3.12 creados, sumas SHA-256 comprobadas |

## Interfaz inspirada en Poe Writer

[Comparación y fuentes](POE_WRITER.md) · [Plan de mejoras](ROADMAP.md)

- Con eventos de puntero de egui se abrió el menú, se cerró con clic fuera, se fijó la barra, se aplicó negrita y se retiró desde la barra flotante. El contador abrió el calendario y Esc cerró Apariencia. Se comprobó febrero de 2024 con inicio en jueves y 29 días.
- El historial agrupó cambios de listas y encabezados sobre dos líneas con Unicode descompuesto. Se probó el tachado reversible y el bloqueo en lectura. La prueba de reinicio conservó tema, barra, tamaño, interlineado y ancho. La migración desde el esquema 1 leyó una vista anterior sin esos campos.
- Una primera captura mostró saturación de la cola al enviar tres altas de capítulos y consultas consecutivas. El recuento ahora espera a que la cola quede libre. La prueba de regresión verifica los tres capítulos. La prueba de almacenamiento distingue cero palabras de un capítulo ausente y excluye los títulos.
- Se repitió el recorrido gráfico con el control de errores activo. Se inspeccionaron la posición de las herramientas, el menú, la apariencia, el foco, la vista del proyecto de tres capítulos y el calendario de la sesión temporal. Los fotogramas de Poe proceden de vídeos públicos. La validación interactiva sólo corresponde a CrabWriter.

## Evidencia por área

- La prueba previa de TextEdit recibió «México, niño. ¡Sí!» y contó tres palabras. El widget completo se probó después con texto descompuesto, retroceso, confirmación IME simulada, pegado, historial, búsqueda, estilo, autoguardado y reapertura.
- proptest ejecutó secuencias aleatorias de inserción, sustitución y borrado. Se comparó el contador incremental con el cálculo completo y el estado tras deshacer y rehacer.
- Se probaron cambios durante un guardado, cierre normal y perfil reabierto. Se provocaron conflictos escribiendo desde fuera, eliminación del archivo, entrada inválida, pérdida de sesión con copia pendiente, apertura simultánea y migración desde esquema 0. Se recuperó el borrador en otro archivo.
- Se simuló una sesión de 1 000 palabras en un Context de egui, la exclusión de pegado, la salida F12 durante confirmación y el registro de dos resultados diferentes. El dominio incluye pruebas de tiempo vencido, interrupción, abandono y restauración. No se activó primer plano en el escritorio personal.
- Se verificaron orden e identidad de capítulos, selección de exportación y relectura de manifiesto. Se compararon TTR y MATTR, palabras personales, sugerencias, racha rota e idempotencia de sesiones. Se reabrieron DOCX y EPUB como archivos ZIP y se comprobó texto XML escapado. El motor Typst generó un PDF con cadenas que incluían comillas y llamadas a panic y read como contenido literal.
- Se inspeccionó la ventana en blanco, claro, oscuro, minimalista, foco con máquina de escribir, menú, configuración del compromiso, biblioteca, manuscritos, progreso, zoom 150 %, Markdown y cuerpo de 10 000 palabras. Se corrigieron divisores, transiciones y altura del diálogo. Para repetir, usa los comandos de CONTRIBUTING.md.
- Se extrajo el ZIP y se ejecutó el instalador en modo silencioso en una ruta única de artifacts/, sin crear acceso directo personal. El contenido de ambos incluyó binario, README, licencias de las cuatro fuentes e inventario de dependencias. El instalador también produjo Uninstall.exe. Los dos ejecutables de la aplicación coincidieron por SHA-256 con el binario release.

El ejecutable release de dist/ también arrancó con un perfil nuevo en artifacts/. Se comprobó la ventana CrabWriter, la creación de activity.redb, profile.lock y un Markdown vacío y la salida 0 tras solicitar un cierre normal al gestor de ventanas.

Se conservó el texto original de los avisos OFL, incluido el espacio final en la línea 21 de cada archivo.

## Artefactos locales

| Archivo | SHA-256 |
| --- | --- |
| crabwriter.exe | `5a1424f573654b5a03b0d70197d4ae08f2004f6ecd1733d4627dbaceb873fdf4` |
| CrabWriter-0.1.0-dev-windows-x86_64.zip | `94feeb56e03a2ebf5f87ed0b974ddba8c508bd0dec6025635ae905b270e59098` |
| CrabWriter-0.1.0-dev-windows-x86_64-setup.exe | `94df43372aafd5dc7ca9838c76a60c1e7ae3317061062f4f91052789df072756` |

NSIS provino del [archivo de MacPorts](https://distfiles.macports.org/nsis/nsis-3.12.zip), con SHA-256 56581f90db321581c5381193d796fffcf2d24b2f8fed2160a6c6a3baa67f2c4f. Los paquetes están en dist/, fuera de Git.

## Pendientes de verificación

Windows 10 y 11 en equipos limpios, instalación interactiva, desinstalación y actualización, otros sistemas, distribución firmada, auditoría de licencias y vulnerabilidades con cargo-deny, ejecución de GitHub Actions, teclados físicos y lectores de pantalla, IME completo, suspensión y cambio de monitor, fallos reales de energía, permisos y disco lleno, latencia de interfaz y uso prolongado. Los resultados de rendimiento parciales están en PERFORMANCE.md. El alcance por versión se detalla en ROADMAP.md.

## Capturas de la ventana nativa

[Página inicial](screenshots/vacio.png) · [Claro](screenshots/claro.png) · [Oscuro](screenshots/oscuro.png) · [Foco y centrado](screenshots/foco.png) · [Markdown](screenshots/markdown.png) · [Configuración de compromiso](screenshots/compromiso.png)
