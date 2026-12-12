# Rendimiento

Medición local del 12 de diciembre de 2026 en Windows x64, Intel Core i5-9400 de 2.90 GHz, Rust 1.96.0 y perfil release. Repite con `cargo run --release --locked -p crabwriter-editor --example latency`.

El ejemplo genera párrafos de cinco palabras. Hace 101 repeticiones de cada operación en el centro del documento. Mide insertar una ñ, obtener los límites UTF-8 de una selección de ocho caracteres y envolverla con dos pares de asteriscos. El tiempo de deshacer queda fuera de las muestras. Las cifras expresan **mediana / percentil 95 en milisegundos**.

| Palabras | Inserción | Selección | Negrita |
| ---: | ---: | ---: | ---: |
| 1 000 | 0.0041 / 0.0045 | 0.0031 / 0.0040 | 0.0102 / 0.0309 |
| 10 000 | 0.0337 / 0.0387 | 0.0306 / 0.0322 | 0.0668 / 0.0860 |
| 100 000 | 0.3292 / 0.4507 | 0.3054 / 0.3853 | 0.6565 / 0.8615 |
| 1 000 000 | 3.8054 / 4.4820 | 3.0463 / 3.7856 | 7.3352 / 8.5855 |

El percentil 95 de negrita sube de 0.0860 a 0.8615 ms al multiplicar por diez la extensión de 10 000 palabras. Así se puede aislar el coste del búfer respecto del dibujo. La prueba sólo cubre el motor. Quedan por medir la latencia desde la pulsación hasta la pantalla, memoria, CPU en reposo y desplazamiento.

Un String contiguo desplaza la cola al insertar. Se mantiene una marca por byte. El recuento vuelve a segmentar las líneas afectadas. Con texto muy largo sin saltos de línea ese coste puede superar el de esta muestra. La búsqueda y disposición visual pueden recorrer el documento entero. TextEdit 0.36.2 toma copias para el historial interno aun cuando el adaptador limpia la historia del cuerpo. La optimización prioritaria es virtualizar por bloques sin romper navegación, marcas ni composición IME. Medir por separado la generación de instantáneas para guardado, la cola y el recorrido gráfico.
