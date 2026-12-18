# Compilador de mundos (F4)

## Frontera

`worldgen` es una biblioteca determinista. No conoce SQLite, Tauri, UI ni red. La aplicación entrega tópico y semilla; recibe `Compilado` y persiste el `Run` únicamente después de compilarlo. La investigación opcional permanece aislada en `research`; hoy el camino normal es local y marca `sin_fuentes` si no hay una caché aportada por la capa anfitriona.

## Pipeline actual

1. `topic::normalizar` pliega mayúsculas y diacríticos; `topic::clasificar` detecta género, época y dominios con léxico local y escoge la plantilla semántica de mayor solapamiento.
2. `ontology` construye entidades locales a partir de la plantilla temática.
3. `geography` produce ocho asentamientos, bioma, elevación, recurso y coordenadas. Los topónimos duplicados se desambiguan por ID. Dos ríos parten de las cotas más altas y terminan en el borde marino del mapa SVG.
4. `history` construye seis hitos causales ordenados entre los años 200 y 800. Al menos dos conservan agravio y plazo.
5. `factions` produce siete facciones con objetivo, método, recurso, grieta interna y conflictos con detonante y vencimiento.
6. `seal` genera ocho personajes ligados a facciones, con voz, secreto, temor y agenda de tres pasos; añade una relación previa por personaje.
7. `seal` crea relojes para los agravios activos, verifica el canon y fija una semilla derivada del tópico y entrada. La escena de apertura y las relaciones se guardan en el log del `Run`.

La entrada libre usa una plantilla local como fuente de repertorio semántico, pero conserva el tópico literal como título/premisa y persiste su clasificación. No es un generador abierto de lenguaje: variedad se obtiene por combinatoria controlada y semilla.

## IPC

`world.draft.create` prepara un borrador local sin sellarlo. `world.draft.reroll`, `world.draft.pin`, `world.draft.edit` y `world.draft.discard` operan por sección e ID estable; el descartado aplica mínimos estructurales y reasigna personajes si desaparece su facción. `world.seal` congela canon y guarda el proyecto. Se conserva `world.compile` como atajo de compilación directa. Ninguna de estas operaciones contacta un endpoint.

## Límites y cierre

- No se incorpora corpus externo sin fuente y licencia aprobadas. El corpus léxico authored in-repo es repertorio ficcional, no investigación factual; el motor no accede a la red.
- La UI presenta las siete etapas. Los borradores conservan entrada, semilla y operaciones en un diario SQLite versionado; al iniciar se reconstruyen determinísticamente. Hay prueba de edición tras reabrir el store. La ejecución del test Rust para esta nueva integración queda pendiente del próximo CI.
- Se amplían invariantes de coordenadas, ríos, cronología, facciones y vínculos a 96 semillas de estrés, además de la matriz existente de 20 tópicos × 3 semillas. El test Rust debe validarse en CI; el recorrido manual de reinicio y reapertura continúa pendiente.
- La UI ofrece retratos vectoriales locales y seis composiciones SVG de fondo deterministas. Una verificación estética en la WebView nativa y tamaños de pantalla reales continúa siendo manual.
- La validación cruzada anterior pasó en CI del commit `351de0c`; esta ampliación requiere su propio CI. No se ejecuta Rust localmente en este entorno.
