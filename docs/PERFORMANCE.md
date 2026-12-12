# Rendimiento

Ejecutar `cargo run --release --locked -p crabwriter-editor --example latency`. El ejemplo crea párrafos de cinco palabras, inserta una ñ en el centro 101 veces y revierte cada edición fuera del intervalo medido. Incluye la conversión de índices, modificación del texto, procedencia y contador local.

| Palabras | Mediana | p95 |
| ---: | ---: | ---: |
| 1 000 | 0.0038 ms | 0.0051 ms |
| 100 000 | 0.3174 ms | 0.4271 ms |
| 1 000 000 | 4.1731 ms | 4.6878 ms |

Una corrida local en Windows x64, Rust 1.96.0, perfil release, diciembre de 2026. Estos datos sólo describen el motor con ese corpus. Faltan latencia de pulsación a pantalla, memoria, CPU en reposo, tiempo de arranque, repeticiones en hardware de referencia, desplazamiento y pruebas prolongadas. No se ha demostrado una meta de 60 FPS ni edición gráfica fluida a 100 000 palabras.

Un String contiguo desplaza la cola al insertar. Se mantiene una marca por byte. La búsqueda y disposición visual pueden recorrer el documento entero. TextEdit 0.36.2 toma copias para el historial interno aun cuando el adaptador limpia la historia del cuerpo. La optimización prioritaria es virtualizar por bloques sin romper navegación, marcas ni composición IME. Medir por separado la generación de instantáneas para guardado, la cola y el recorrido gráfico.
