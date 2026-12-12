# ADR 0006 · Sesión voluntaria

Aceptado para la versión de desarrollo.

La máquina de estados reside en core. La interfaz traduce transiciones a peticiones reversibles al gestor de ventanas y nunca intercepta teclas globales. El tiempo máximo y la salida de emergencia son independientes de la meta. No se guarda estado de bloqueo.
