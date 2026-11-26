# Kit visual

1. `theme.css` + `motion.css` antes que cualquier otro estilo.
2. `<canvas id="atmosphere">` fija, `z-index: 0`, detrás del contenido.
3. Envolver la vista en `.stage`.
4. Llamar `bindComposer(textarea)`, `observeReveal()`, `setHp(barra, hp, max)`, `setClock(reloj, v, max)`.
5. Tras cada respuesta, `refreshVisual(response.headers)`.

Paletas por género: JJK violeta/magenta, DBZ ámbar/carmesí, Saint Seiya oro/bermellón,
Digimon verde-cian, Pokémon verde/dorado, Bleach azul acero/rojo.

Atribución obligatoria (criterio 146): animaciones inspiradas en Animista y Hover.css (MIT),
patrones de superficie inspirados en ReactBits y Aceternity UI, fondos compatibles con
aidesigner.ai y animatedbackgrounds.me.
