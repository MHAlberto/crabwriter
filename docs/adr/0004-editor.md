# ADR 0004 · Adaptador TextBuffer

Aceptado para la versión de desarrollo.

El widget necesita acceso contiguo. Buffer usa un String y deltas con procedencia. No hay conversión Rope a String en cada cuadro. Ropey merece una nueva evaluación junto con disposición virtualizada y pruebas de selección entre bloques.
