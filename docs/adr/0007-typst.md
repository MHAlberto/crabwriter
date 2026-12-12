# ADR 0007 · Publicación aislada

Aceptado para la versión de desarrollo.

Sólo se compila fuente generada por la aplicación. Cada línea se representa como una cadena escapada. El adaptador usa un directorio temporal como raíz con su propia copia de Lora y espera un proceso con límite de tiempo. Se evita enlazar el compilador al arranque. Sin Typst instalado siguen disponibles los demás formatos y la fuente .typ.
