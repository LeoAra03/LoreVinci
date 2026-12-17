# crates/worldgen — compilador de mundos

Pipeline determinista (Anexo K): `tópico → borrador → sellado`. Sin red:
la investigación es local (`research`) y su ausencia marca el resultado
como `sin_fuentes`; la caché de la wiki vive 30 días (`TTL_30_DIAS`).

Módulos: `topic` (20 tópicos jugables + normalización), `lexicon`
(12 familias fonológicas; topónimos `-holm/-darwin/-kesh/-vora/-lin`),
`research` (wiki local con caché), `ontology` (entes del mundo),
`geography` (lugares + mapa SVG determinista sin scripts), `history`
(hitos), `factions` (24 arquetipos, 10 facciones, conflictos 6×6) y
`seal` (borrador con fijar/reroldar/editar/descartar y sellado de canon
con `fork("repair")` ante incoherencias).

Ejemplo ejecutable (también es doctest de `lib.rs`):

```rust
use worldgen::{compilar, topic};
let uno = compilar("mercado-recuerdos", None, "Probadora", "semilla-a").unwrap();
let otro = compilar("mercado-recuerdos", None, "Probadora", "semilla-a").unwrap();
assert_eq!(uno.sellado, otro.sellado);
assert_eq!(topic::TOPICOS.len(), 20);
```

Reglas: el motor no conoce la UI ni la red; toda aleatoría entra por `Rng`
inyectado (mismo tópico y semilla, mismo mundo byte a byte); un mundo
incoherente se repara con `fork("repair")` y, si persiste, la pieza se
omite con aviso.
