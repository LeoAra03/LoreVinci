# crates/store — persistencia

Esquema completo en el Anexo A del encargo. Reglas: escritura atómica por
turno idempotente por `turn_id`, bloqueo por proyecto, copia cada 20 turnos
y cada 10 minutos de edición con rotación de cinco, exportación JSON con
SHA-256, `PRAGMA journal_mode=WAL`, nada sale del equipo.

Adaptador `Storage` (Anexo S): `SqliteStorage` en escritorio, `IdbStorage`
en la build web opcional. El motor nunca ve `Storage`.
