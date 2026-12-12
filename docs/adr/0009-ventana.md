# ADR 0009 · Cabecera de ventana y distribución nativa

Aceptada para 0.1.0-dev. Complementa los ADR 0001, 0003 y 0008.

En Windows usamos una cabecera de 48 puntos dibujada por egui. El gestor de ventanas conserva movimiento, tamaño, minimización y maximización mediante ViewportCommand. La aplicación obtiene el estado de maximización del sistema en cada fotograma y separa F11 del estado maximizado. La X y Alt+F4 usan la misma secuencia de cierre, que espera al trabajador. Las áreas de ajuste de tamaño se deshabilitan al maximizar. El argumento --marco-del-sistema permite usar los controles originales. En Linux y macOS se conservan los controles del escritorio.

El esquema 3 conserva metas diarias y semanales y la preferencia de ocultación. La migración desde 0, 1 o 2 toma primero una copia de la base cerrada. Las fechas civiles anteriores siguen siendo cadenas ISO. El recuento de proyectos comprueba el contenido de cada capítulo y reutiliza el resultado si coincide el SHA-256.

El logo se usa como icono de la aplicación. Los descargadores son ejecutables independientes, sin invocación desde el editor. Se compilan con el hash de su instalador. La publicación de la versión preliminar en GitHub requiere validación de los tres sistemas y una auditoría de dependencias.
