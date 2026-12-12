# Rendimiento

Medición local del 12 de diciembre de 2026 en Windows x64, Intel Core i5-9400 de 2.90 GHz, Rust 1.96.0 y perfil release. Repite con `cargo run --release --locked -p crabwriter-editor --example latency`.

El ejemplo genera párrafos de cinco palabras. Hace 101 repeticiones de cada operación en el centro del documento. Mide insertar una ñ, obtener los límites UTF-8 de una selección de ocho caracteres y envolverla con dos pares de asteriscos. El tiempo de deshacer queda fuera de las muestras. Las cifras expresan **mediana / percentil 95 en milisegundos**.

| Palabras | Inserción | Selección | Negrita |
| ---: | ---: | ---: | ---: |
| 1 000 | 0.0036 / 0.0038 | 0.0031 / 0.0031 | 0.0073 / 0.0078 |
| 10 000 | 0.0329 / 0.0411 | 0.0310 / 0.0385 | 0.0646 / 0.0678 |
| 100 000 | 0.3327 / 0.4645 | 0.3045 / 0.3800 | 0.6554 / 0.8639 |
| 1 000 000 | 4.2462 / 5.3134 | 3.1677 / 3.6903 | 7.2571 / 8.6162 |

El percentil 95 de negrita sube de 0.0678 a 0.8639 ms al multiplicar por diez la extensión de 10 000 palabras. Así se puede aislar el coste del búfer respecto del dibujo. La prueba sólo cubre el motor. Quedan por medir la latencia desde la pulsación hasta la pantalla, memoria, CPU en reposo y desplazamiento.

Un String contiguo desplaza la cola al insertar. Se mantiene una marca por byte. La búsqueda y disposición visual pueden recorrer el documento entero. TextEdit 0.36.2 toma copias para el historial interno aun cuando el adaptador limpia la historia del cuerpo. La optimización prioritaria es virtualizar por bloques sin romper navegación, marcas ni composición IME. Medir por separado la generación de instantáneas para guardado, la cola y el recorrido gráfico.
