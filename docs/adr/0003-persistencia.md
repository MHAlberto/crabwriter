# ADR 0003 · Archivos y redb

Aceptado para la versión de desarrollo.

Optamos por redb para actividad con transacciones locales y migración de esquema en Rust. Los Markdown tienen un protocolo propio de pendiente, copia previa, comprobación de huella y reemplazo. Una transacción de redb no protege al sistema de archivos.
