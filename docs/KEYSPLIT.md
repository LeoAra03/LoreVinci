# Reparto 40/60

- **40 % público quemable**: claves con presupuesto diario en `keyring` (IndexedDB). Si se queman, se purgan solas.
- **60 % secreto**: secrets del Worker `gateway`, nunca llegan al cliente.

Regla: ninguna clave secreta se sirve a un cliente anónimo sin cuota. El gateway cuenta por IP y corta en 402.

Objetivo antes de difundir: **25 unsecure + 12 openrouter + catch-all vivo**.
