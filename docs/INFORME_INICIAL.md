# Informe técnico previo a la implementación · 12 de diciembre de 2026

La carpeta CrabWriter estaba vacía, sin .git. [GitHub](https://github.com/MHAlberto/crabwriter) informó tamaño 0 y rama main. La copia vecina de [CrabPDF](https://github.com/MHAlberto/crabpdf) declara 0.9.0 en Cargo.toml. Revisé su AGENTS.md, Cargo.toml, docs/ARCHITECTURE.md y distribución en crates. Difieren las versiones citadas por sus documentos, por lo que tomo como referencia los contratos del código local. Separamos modelos, comandos, trabajo serializado y composición gráfica como el lector. Conservamos su disciplina de perfiles de prueba independientes, resultados versionados, verificación gráfica y distribución separada de publicación. No necesitamos su SDK, PDFium ni conversores.

[Poe](https://www.getpoe.com/) combina proyectos por carpeta, metas, temporizador, calendario, foco y controles contextuales offline. Conviene que la navegación sea transitoria y el guardado más frecuente que su intervalo anunciado de 60 s. [iA Writer](https://ia.net/writer) muestra cómo conservar Markdown reconocible con pocas marcas visuales. [FocusWriter](https://gottcode.org/focuswriter/) destaca por restaurar la posición y ocultar controles. En CrabWriter la página se abre directamente y los controles desaparecen por elección del autor.

## Decisiones y riesgos

- Rust 1.96, edición 2024, workspace con dominio, motor, aplicación, almacenamiento, runtime y escritorio. Separar adaptadores adicionales cuando tengan responsabilidades comprobables.
- Probar egui/eframe 0.36.2 con Glow, disponible y fijado en CrabPDF. TextEdit ofrece cursor, selección, IME y composición personalizada. Su historial interno copia el texto enfocado y su disposición no se limita a la ventana visible. Medir antes de prometer fluidez en novelas. [Iced](https://docs.rs/iced/latest/iced/widget/text_editor/) ofrece Content y Action con un segundo modelo de entrada. Considerar composición especializada con Cosmic Text si fallan los ensayos de escritura.
- Markdown UTF-8, una fuente editable. [Ropey](https://docs.rs/ropey/) permite ediciones por escalares pero TextBuffer pide str contiguo. Empezar con cadenas y unicode-segmentation. Diferenciar bytes, escalares y grafemas.
- Fuente [Lora](https://github.com/google/fonts/tree/main/ofl/lora) con OFL, diálogos rfd, metadatos con serde, huellas SHA-256, colas acotadas std. [redb](https://docs.rs/redb/) como único motor transaccional para actividad. Los archivos requieren su propia recuperación. Riesgos principales en cambios externos simultáneos, permisos, composición IME, cierres y sesiones interrumpidas.

## Orden de entrega y aceptación

1. Editar y reabrir un texto español con título, deshacer, rehacer, tema y contador. Probar Unicode compuesto, preservación de archivos importados, guardado automático, fallo recuperable, conflicto sin pérdida y restauración en perfil aislado.
2. Combinar modos, buscar y reemplazar. Probar entrada real del widget y capturas en claro y oscuro. Exigir salida inmediata, plazo y restauración antes de activar compromisos.
3. Incorporar libros, actividad local y publicación por incrementos con pruebas de orden, idempotencia y escape. Distinguir las verificaciones locales de lo pendiente en cada sistema. Requerir formato, clippy estricto, pruebas, build release, documentación y grafo antes de una entrega. Ninguna publicación automática.
