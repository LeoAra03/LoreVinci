# `worldgen` — compilador determinista de mundos

Compila un tópico predefinido o texto libre en un mundo jugable sin red. El pipeline genera ontología local, geografía SVG, ríos con nacimiento en altura y desembocadura en el mar, historia fechada, facciones con objetivos/recursos/grietas y un elenco con agendas y relaciones previas.

## Uso

```rust
let world = worldgen::compilar_tema(
    "Una ciudad medieval de fuego y agua",
    None,
    "Probadora",
    "semilla fija",
)?;
assert_eq!(world.epoca, "medieval");
assert_eq!(world.elenco.len(), 8);
```

La misma entrada y semilla produce el mismo sellado, mapa y estado jugable. La compilación no inicia peticiones de red; cuando no existe caché de investigación devuelve `sin_fuentes`. El enriquecimiento externo opcional queda en la capa de aplicación.

## Contrato implementado en F4

- 20 tópicos semilla y tópico libre con clasificación léxica local.
- 8 asentamientos sin colisiones de nombres, 2 ríos y mapa SVG estático determinista.
- 6 hitos en el intervalo de años 200–800; dos agravios activos con plazo.
- 7 facciones (dentro del intervalo 5–9), cada una con objetivo, método, recurso y grieta.
- 8 personajes, cada uno asociado a una facción, con agenda de tres pasos y voz.
- Red inicial de relaciones y borrador con fijar, rerollear, editar y descartar.
- Canon sellado y archivo de partida serializable desde IPC.

## Pruebas

`cargo test -p worldgen` cubre compilación offline de los 20 tópicos, repetibilidad con semillas, mapa y cauces, coherencia estructural, tópico libre y operaciones del borrador.
