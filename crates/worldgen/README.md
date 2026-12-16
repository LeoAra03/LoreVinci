# crates/worldgen — compilador de mundos

Pipeline determinista (Anexo K): `topic → norm → classify → research →
ontology → geography → history → factions → cast → relations → clocks →
seal → opening`. Sin red obligatoria: el corpus local de `assets/corpus/`
suficiente; la investigación en vivo se cachea y su ausencia marca el mundo
como `sin_fuentes`.

Reglas: el motor no conoce la UI ni la red; toda aleatoría entra por `Rng`
inyectado; un mundo incoherente se descarta y se recompila con `fork("repair")`.
