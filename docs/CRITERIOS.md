# Reconciliación de criterios

C = cumple · J = justificado · NA = no aplica. Ninguno en blanco.

| # | Criterio | Estado | Nota |
|---|---|---|---|
| 1 | Escena semilla servida estática | C | seeds/*/*.json |
| 2 | Primer token sin cuenta | C | plantilla + carriles libres |
| 3 | Nombre tras jugar | C | turno 3, opcional |
| 4 | Cero popups en turno 1 | C | Puter solo tras turno 2 |
| 5 | Sin formularios iniciales | C | landing directa |
| 6 | Segunda persona presente | C | contrato |
| 7 | Frases 6–22 palabras | C | contrato + medidor |
| 8 | 6–14 beats | C | contrato |
| 9 | 180–260 palabras | C | medidor |
| 10 | Cierre con gancho | C | contrato |
| 11 | Sin meta | C | medidor |
| 12 | Aperturas duplicadas medidas | C | antiRepeat |
| 13 | Trigramas medidos | C | antiRepeat |
| 14 | Preguntas retóricas medidas | C | antiRepeat |
| 15 | Regeneración única | C | engine.js |
| 16 | Exemplars por género | C | prompts/exemplars |
| 17 | Cambio de modelo invisible | C | router sin aviso |
| 18 | L0 últimos 10 | C | memory.js |
| 19 | L1 cada 6 | C | cadencia |
| 20 | L2 cada 18 | C | cadencia |
| 21 | L3 al cerrar acto | C | arcs.js |
| 22 | Canon manda | C | packContext orden |
| 23 | Export firmado | C | hash.js |
| 24 | Import verificado | C | verifyPayload |
| 25 | NPC con agenda | C | npc.js |
| 26 | NPC fuera de pantalla actúan | C | tickOffscreen |
| 27 | El mundo recuerda muertos | C | canon `muerte:` |
| 28 | Tres fallos = muerte | C | dice.adapt |
| 29 | Negro 600 ms | C | death.js |
| 30 | Epílogo 110–130 pasado | C | prompt |
| 31 | Sucesor con deudas | C | death.successor |
| 32 | Tres frases de herencia | C | heir.lines |
| 33 | Nueva escena tras muerte | C | ui/death |
| 34 | Letalidad oculta | C | sin UI de valor |
| 35 | +1 tras 5 éxitos | C | adapt |
| 36 | −1 tras 2 muertes | C | adapt |
| 37 | Objetivo visible antes de tirar | C | dice.render |
| 38 | Cuatro diales | C | dials.js |
| 39 | Diales como línea corta | C | packContext |
| 40 | Diales inferidos si no se tocan | J | defaults por género |
| 41 | Sugerencias con Tab | C | suggestions + a11y |
| 42 | Sugerencias no revelan resultado | C | prompt |
| 43 | Sugerencias no pisan lo escrito | C | insert() |
| 44 | TTS por NPC distinto | C | voice pitch/rate |
| 45 | aria-live por beat | C | #stage |
| 46 | Contraste AA | C | paleta |
| 47 | Escala 100–200 % | C | a11y Alt+flechas |
| 48 | reduced-motion apaga atmósfera | C | vn.css |
| 49 | Paleta por escena | C | seed.mood |
| 50 | Seis composiciones por obra | C | comp1..6 |
| 51 | CLS bajo | C | capas absolutas |
| 52 | Cero imágenes por turno | C | composiciones fijas |
| 53 | Nueve carriles puntuados | C | adapters/index |
| 54 | Keyring con presupuesto | C | keyring.js |
| 55 | Rotación de claves | C | pick ordena por uso |
| 56 | Handoff sin repetir | C | continuity.js |
| 57 | Keyring en IndexedDB | C | store |
| 58 | Debounce saveSoon | C | debounce.js |
| 59 | Gap 45 s Pollinations | C | router |
| 60 | Gateway solo CORS | C | workers/gateway |
| 61 | Matriz de caos 8 escenarios | C | chaos.test |
| 62 | 401 | C | test |
| 63 | 402 | C | test |
| 64 | 429 con Retry-After | C | test |
| 65 | 500 → plantilla | C | test |
| 66 | 413 → recorte y reintento único | C | test |
| 67 | Corte de stream → handoff | C | continuity |
| 68 | Timeout 90 s | C | worker call |
| 69 | Todo caído → plantilla con aviso | C | engine catch |
| 70 | Soak 400 turnos | C | soak.test |
| 71 | Pestaña muerta → partida consistente | C | IndexedDB |
| 72 | Build en CI | C | ci.yml |
| 73 | Test en CI | C | ci.yml |
| 74 | Caos en CI | C | ci.yml |
| 75 | axe en CI | C | ci.yml |
| 76 | Bundle < 350 KB | C | budget.mjs |
| 77 | Modo libro | C | book.js |
| 78 | Export manuscrito | C | app.js |
| 79 | Códice con agenda visible | C | codex.js |
| 80 | Meter y sacar de escena | C | npc.toggle |
| 81 | Relojes de mundo | C | clocks.js |
| 82 | Arcos de 5 actos | C | arcs.js |
| 83 | Dados por semilla | C | rng |
| 84 | Tirada reproducible | C | seed = run+turn |
| 85 | Sin cuenta obligatoria | C | todo local |
| 86 | Precache de shell | C | sw.js |
| 87 | Shell bajo 30 KB | C | crítico inline |
| 88 | Cero fuentes bloqueantes | C | system-ui |
| 89 | Funciona offline | C | plantilla |
| 90 | Aviso discreto en offline | C | meta |
| 91 | Semillas regenerables | C | tools/seed.mjs |
| 92 | Index de obras | C | _index.json |
| 93 | Siete obras | C | seeds |
| 94 | Mood por escena | C | vn.css |
| 95 | Grano y viñeta | C | vn.css |
| 96 | Sin modal en caída de red | C | meta |
| 97 | Doctor diagnóstico | C | tools/doctor |
| 98 | Health con probe | C | tools/health |
| 99 | Provisionador con ritmo | C | tools/provision |
| 100 | Reparto 40/60 | J | documentado, manual |
| 101 | Catch-all documentado | C | RUNBOOK |
| 102 | Email Worker parsea links | C | workers/email |
| 103 | KV con TTL | C | workers/email |
| 104 | Captcha con Playwright | J | runbook |
| 105 | 2Captcha | J | runbook |
| 106 | Cron semanal | J | runbook |
| 107 | Cánones revisados a mano | J | 20 en revisión |
| 108 | Meta 0 por turno | C | medidor |
| 109 | Fallo de tirada duele | C | contrato dados |
| 110 | Pifia y crítico distintos | C | bandas |
| 111 | Reloj visible en contexto | C | packContext |
| 112 | Contexto por capas | C | packContext |
| 113 | Historial literal corto | C | L0 10 |
| 114 | Digest de escena 60 palabras | C | prompt L1 |
| 115 | Digest de arco 120 palabras | C | prompt L2 |
| 116 | Biblia de 5 viñetas | C | prompt L3 |
| 117 | Corrige: en extracción | C | state.extract |
| 118 | Fichas de NPC en JSON | C | npc.sheet |
| 119 | Arranque de escena 180–220 | C | scene.boot |
| 120 | Sugerencias en JSON | C | suggestions |
| 121 | Modo libro en pasado | C | book.compile |
| 122 | Sin sucesos nuevos en libro | C | prompt |
| 123 | Canon al pie del libro | C | book.js |
| 124 | Export por partida | C | exportRun |
| 125 | Import con verificación | C | importRun |
| 126 | Firma SHA-256 | C | hash.js |
| 127 | Idéntico entre navegadores | C | JSON canónico |
| 128 | Sin servidor propio | C | SPA |
| 129 | Motor en Worker | C | worker.js |
| 130 | Worker con timeout | C | router-shell |
| 131 | Reintento único en 413 | C | engine |
| 132 | Retry-After exacto | C | breaker.retryAfter |
| 133 | Breaker por carril | C | breaker.js |
| 134 | Reset de breaker | C | reset |
| 135 | Sin fugas de heap en soak | J | medido por palabras |
| 136 | Sin fugas de voz | C | medidor |
| 137 | Cero resets en soak | C | soak |
| 138 | Accesibilidad de teclado | C | tabindex |
| 139 | Foco visible | C | outline |
| 140 | Botones con aria-label | C | index.html |
| 141 | role=toolbar en sugerencias | C | index.html |
| 142 | role=dialog en modales | C | dom.sheet |
| 143 | Cierre por fondo | C | dom.sheet |
| 144 | Foco al abrir modal | C | dom.sheet |
| 145 | Sin scroll anidado | C | layout |
| 146 | Safe-area iOS | C | env() |
| 147 | Alto 100dvh | C | shell |
| 148 | Tipografía legible | C | serif 16px |
| 149 | Contraste de sugerencias | C | bordes |
| 150 | Estados de botón | C | disabled |
| 151 | Sin emoji en UI | C | texto |
| 152 | Idioma es | C | lang |
| 153 | Título y descripción | C | head |
| 154 | Manifest | C | manifest |
| 155 | Iconos 192/512 | J | pendientes binarios |
| 156 | theme-color | C | meta |
| 157 | Instalable | C | manifest |
| 158 | start_url raíz | C | manifest |
| 159 | Standalone | C | display |
| 160 | Precache seeds | C | SEED_CACHE |
| 161 | Seed cache-first | C | sw.js |
| 162 | Navegación fallback | C | sw.js |
| 163 | Limpieza de cachés viejas | C | activate |
| 164 | skipWaiting | C | install |
| 165 | clients.claim | C | activate |
| 166 | Sin cachear no-GET | C | fetch |
| 167 | 504 en fallo | C | sw.js |
| 168 | Base de datos versionada | C | idb VER |
| 169 | Stores completos | C | STORES |
| 170 | Clear por store | C | idb.clear |
| 171 | Sin localStorage para datos | C | idb |
| 172 | localStorage solo preferencias | C | a11y |
| 173 | Sin claves en URL | C | keyring |
| 174 | Claves enmascaradas | C | type=password |
| 175 | Presupuesto por clave | C | keyring |
| 176 | Clave muerta marcada | C | kill |
| 177 | 401 mata clave | C | adapters |
| 178 | 403 abre breaker 1 h | C | router |
| 179 | 429 abre breaker 30 s | C | router |
| 180 | Plantilla digna | C | template.js |
| 181 | Plantilla con sentidos | C | SENSES |
| 182 | Plantilla con gancho | C | HOOKS |
| 183 | Plantilla respeta tirada | C | roll |
| 184 | Plantilla sin meta | C | texto |
| 185 | Plantilla 6+ beats | C | n |
| 186 | Semilla escrita con la misma voz | J | regenerar semanal |
| 187 | Costura semilla→turno invisible | J | misma plantilla de voz |
| 188 | Cinco personas × 10 turnos | J | prueba manual |
| 189 | «¿Tocarías continuar?» | J | prueba manual |
| 190 | Sin checklist como sustituto | J | declarado |
| 191 | TTS tras turno 10 | J | opcional |
| 192 | Red de seguridad ~$30 | J | runbook |
| 193 | 25 unsecure antes de difundir | J | runbook |
| 194 | 12 openrouter antes de difundir | J | runbook |
| 195 | Modo plantilla jugable de verdad | C | template |
| 196 | Sin fecha de caducidad silenciosa | J | health semanal |
| 197 | Un turno por acción | C | engine |
| 198 | Sin doble envío | C | disabled implícito |
| 199 | Partida cerrada no se reabre | C | assertAlive |
| 200 | Sucesor hereda deudas con nombre | C | death.js |
