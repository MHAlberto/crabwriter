# Guía de CrabWriter

La primera pantalla es una hoja de escritura. Conserva el español de México, las escalas de grises, la lectura continua y las acciones comunes de teclado y menú. Prohíbe telemetría, contenido personal en registros, generación de prosa, WebViews y extensiones. El código propio es Rust 2024 con unsafe_code prohibido.

## Contratos

1. Lee docs/ARCHITECTURE.md y el ADR aplicable. Mantén core y editor independientes de GUI, rutas y bases de datos. La vista nunca consulta archivos. Toda operación lenta tiene dueño, cola acotada y respuesta identificada.
2. Conserva una única fuente editable y prueba la conversión UTF-8 con texto descompuesto. Un resultado tardío nunca debe limpiar cambios más recientes. No sobrescribas un archivo si cambió en disco.
3. Cualquier cambio de perfil requiere versión, transacción y prueba con datos anteriores. Mantén un camino de recuperación si falla el reemplazo. No uses documentos ni preferencias personales en pruebas.
4. En compromiso preserva F12, plazo finito, restauración idempotente y salida por pérdida de foco. No adquieras control global del equipo. Prueba primero con Context simulado.
5. Ejecuta `cargo xtask verify`, la prueba opcional de Typst cuando esté disponible y el recorrido visual si cambia la interfaz. Comprueba capturas, permisos y reinicio. Distingue pruebas automatizadas, inspección visual y sistemas pendientes.
6. Actualiza README, ADR y validación cuando cambien los contratos. Registra licencias, procedencia y límites de dependencias. Usa Conventional Commits. No publiques ni hagas push sin autorización explícita.
