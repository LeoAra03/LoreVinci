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

`world.compile` acepta `{ topic, title?, player?, seed }`. Devuelve el contrato de error envolvente, crea y guarda un proyecto `rol` si la compilación tiene éxito, y responde con metadatos serializables para la forja. No se contacta ningún endpoint.

## Límites pendientes

- Corpus externo atribuible y caché persistida en SQLite; el corpus léxico actual es authored in-repo y no sustituye investigación factual.
- Interfaz por fases para editar/fijar/rerrollear individualmente antes de sellar; ahora la UI permite tópico, semilla y compilación de una vez.
- Pruebas de coherencia geográfica/histórica más amplias, retratos SVG y seis composiciones de novela visual.
- Compilación cruzada de Rust todavía debe validarse en CI para Linux, macOS y Windows.
