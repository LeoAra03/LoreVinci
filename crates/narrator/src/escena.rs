//! Composición de escena (§5.8, capas 1 a 3).
//!
//! Capa 1: esqueleto por gramática según la banda (Anexo C: crítico 10–14,
//! éxito 7–10, parcial 8–12, fallo 6–9, pifia 9–14; a lo sumo dos diálogos
//! seguidos; entorno cada cuatro beats; cierre sin pregunta).
//! Capa 2: relleno desde los bancos tipados (Anexo B), con palabra justa
//! para sostener 180–320 palabras por escena y frases de 6 a 22 palabras.
//! Capa 3: voz por NPC — los diálogos se visten con el registro y la
//! muletilla del personaje.
//!
//! Todo determinista: solo `Run` + `Rng` inyectado; el azar escoge entre
//! candidatos, nunca inventa.

use lv_engine::game::model::Run;
use lv_engine::game::rng::Rng;

use crate::antirep;
use crate::banks;

/// Objetivo de palabras por escena (§5.8: 180–320).
const OBJETIVO_MIN: usize = 190;
const OBJETIVO_MAX: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Apertura,
    Entorno,
    Accion,
    Reaccion,
    Dialogo,
    Banda,
    Transicion,
    Gancho,
}

/// Beat de escena: su texto y los tipos de frase que lo componen (para que
/// las reglas del Anexo C sean verificables sin adivinar por el texto).
#[derive(Debug, Clone)]
pub struct Beat {
    pub texto: String,
    pub tipos: Vec<Tipo>,
}

impl Beat {
    /// Un beat es de diálogo si la mayoría de sus frases lo son.
    pub fn dialogo(&self) -> bool {
        let d = self.tipos.iter().filter(|t| **t == Tipo::Dialogo).count();
        d * 2 > self.tipos.len()
    }

    pub fn entorno(&self) -> bool {
        self.tipos.contains(&Tipo::Entorno)
    }
}

/// Beats por banda (Anexo C), fijos en el punto medio del rango para que la
/// composición sea predecible: 12/8/10/7/11.
pub fn beats_por_banda(banda: &str) -> usize {
    match banda {
        "crítico" => 12,
        "éxito" => 8,
        "parcial" => 10,
        "fallo" => 7,
        _ => 11, // pifia
    }
}

fn banco_por_tipo(tipo: Tipo, banda: &str) -> &'static [String] {
    match tipo {
        Tipo::Apertura => &banks::APERTURAS,
        Tipo::Entorno => &banks::AMBIENTE,
        Tipo::Accion => &banks::ACCIONES,
        Tipo::Reaccion => &banks::REACCIONES,
        Tipo::Dialogo => &banks::DIALOGOS,
        Tipo::Banda => match banda {
            "crítico" => &banks::GESTAS,
            "éxito" => &banks::CONSECUENCIAS,
            "parcial" => &banks::COSTES,
            // El fallo se cuenta con el mundo reaccionando al desacierto:
            // no hay banco de lamentos y el contrato pide narrar, no lamentar.
            "fallo" => &banks::REACCIONES,
            _ => &banks::DESASTRES,
        },
        Tipo::Transicion => &banks::TRANSICIONES,
        Tipo::Gancho => &banks::GANCHOS,
    }
}

/// Escoge una entrada del banco minimizando el reciclado de trigramas contra
/// el buffer y evitando aperturas repetidas. Varias candidatas del `Rng`:
/// el azar propone, la métrica decide.
fn escoger(
    banco: &'static [String],
    tipo: Tipo,
    rng: &mut Rng,
    buffer: &str,
    aperturas: &[String],
    usadas: &mut Vec<String>,
) -> String {
    let mut mejor = String::new();
    let mut mejor_puntaje = f64::MAX;
    for _ in 0..24 {
        let cand = rng.pick(banco).clone();
        if usadas.contains(&cand) {
            continue;
        }
        if tipo == Tipo::Apertura && antirep::apertura_repetida(&cand, aperturas) {
            continue;
        }
        let reciclaje = antirep::reciclado(&cand, buffer);
        if reciclaje < mejor_puntaje {
            mejor_puntaje = reciclaje;
            mejor = cand;
        }
    }
    if mejor.is_empty() {
        // Todo agotado (escenas largas): se acepta la primera candidata
        // nueva sin repetir dentro de la escena.
        for cand in banco.iter() {
            if !usadas.contains(cand) {
                mejor = cand.clone();
                break;
            }
        }
    }
    if mejor.is_empty() {
        mejor = banco[rng.range(banco.len() as u32) as usize].clone();
    }
    usadas.push(mejor.clone());
    mejor
}

/// Moldes de la frase de acción (§5.8: la acción declarada, enmarcada en
/// frases de 6 a 22 palabras con acciones de 1 a 9 palabras). Se escoge el
/// de menor reciclado de trigramas contra el buffer, para que el marco fijo
/// no consuma el presupuesto del Anexo H escena tras escena.
const MOLDES_ACCION: [&str; 6] = [
    "Haces lo que has dicho — {} — y el mundo responde a su ritmo.",
    "Lo has dicho y lo has hecho: {}. El mundo lo recoge a su ritmo.",
    "Obras en consecuencia con tus palabras: {}. El ritmo del mundo te acompaña.",
    "Te atienes a lo dicho: {}. Y el mundo sigue su pulso sereno.",
    "Ni más ni menos de lo dicho: {}. El mundo lo toma y responde.",
    "Cumples tu palabra — {} — y la escena gira a tu compás.",
];

fn frase_accion(raw: &str, rng: &mut Rng, buffer: &str) -> String {
    let act = lv_engine::game::text::trim_words(raw.trim().trim_end_matches(['.', '!', '?']), 9);
    if act.is_empty() {
        return banks::ACCIONES[0].clone();
    }
    let act = lv_engine::game::text::lower_first(&act);
    let mut mejor = String::new();
    let mut mejor_puntaje = f64::MAX;
    for molde in MOLDES_ACCION {
        let cand = molde.replace("{}", &act);
        // Cada frase del molde debe salir en el rango 6–22 (§5.8).
        if !crate::medidor::frases(&cand)
            .iter()
            .all(|f| (6..=22).contains(&banks::palabras(f)))
        {
            continue;
        }
        let puntaje = antirep::reciclado(&cand, buffer);
        if puntaje < mejor_puntaje - f64::EPSILON {
            mejor_puntaje = puntaje;
            mejor = cand;
        } else if (puntaje - mejor_puntaje).abs() <= f64::EPSILON {
            // Empate: el azar decide entre los mejores (determinista vía Rng).
            if rng.range(2) == 1 {
                mejor = cand;
            }
        }
    }
    if mejor.is_empty() {
        MOLDES_ACCION[0].replace("{}", &act)
    } else {
        mejor
    }
}

/// Capa 3: viste un diálogo con la voz del NPC que esté en escena. La
/// muletilla se integra dentro de la frase («…», dice X, muletilla.) para
/// no crear frases por debajo de las 6 palabras (§5.8).
fn vestir_voz(frase: &str, run: &Run, rng: &mut Rng) -> String {
    let elenco: Vec<&lv_engine::game::model::Character> =
        run.onstage().into_iter().filter(|c| !c.ghost).collect();
    if elenco.is_empty() {
        return frase.to_string();
    }
    let c = elenco[rng.range(elenco.len() as u32) as usize];
    let tic = c
        .traits
        .tic
        .trim()
        .trim_end_matches(['.', '!', '?', '…'])
        .trim();
    if tic.is_empty() {
        return frase.to_string();
    }
    // Guarda: la frase vestida nunca sale del rango 6–22.
    if banks::palabras(frase) + banks::palabras(tic) + 1 > 22 {
        return frase.to_string();
    }
    let sin_cierre = frase.trim().trim_end_matches(['.', '!', '?']);
    format!(
        "{sin_cierre}, {}.",
        lv_engine::game::text::lower_first(tic)
    )
}

/// Compone la escena completa para una tirada dada (capas 1–3).
pub fn componer(run: &mut Run, accion: &str, banda: &str, rng: &mut Rng) -> Vec<Beat> {
    let historial = run
        .log
        .iter()
        .filter(|e| e.kind == "narracion")
        .map(|e| e.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let buffer_base = antirep::buffer_sesion(&historial);
    let aperturas_previas: Vec<String> = run
        .log
        .iter()
        .filter(|e| e.kind == "narracion")
        .filter_map(|e| antirep::firma_apertura(&e.text).into())
        .collect();

    let beats_objetivo = beats_por_banda(banda);
    let mut usadas: Vec<String> = Vec::new();
    let mut frases: Vec<(Tipo, String)> = Vec::new();
    let mut buffer = buffer_base.clone();

    let mut push = |frases: &mut Vec<(Tipo, String)>,
                    buffer: &mut String,
                    usadas: &mut Vec<String>,
                    tipo: Tipo,
                    rng: &mut Rng| {
        // Los dos bancos de voz (diálogos con cita y voces con guion)
        // alimentan el mismo slot; el azar escoge cuál.
        let banco = if tipo == Tipo::Dialogo && rng.range(2) == 1 {
            &banks::VOCES[..]
        } else {
            banco_por_tipo(tipo, banda)
        };
        let f = escoger(banco, tipo, rng, buffer, &aperturas_previas, usadas);
        let f = if tipo == Tipo::Dialogo {
            vestir_voz(&f, run, rng)
        } else {
            f
        };
        *buffer = format!("{buffer} {f}");
        frases.push((tipo, f));
    };

    // Esqueleto: apertura, entorno, acción, banda, reacción y gancho.
    push(&mut frases, &mut buffer, &mut usadas, Tipo::Apertura, rng);
    push(&mut frases, &mut buffer, &mut usadas, Tipo::Entorno, rng);
    let accion_txt = frase_accion(accion, rng, &buffer);
    buffer = format!("{buffer} {accion_txt}");
    frases.push((Tipo::Accion, accion_txt));
    push(&mut frases, &mut buffer, &mut usadas, Tipo::Banda, rng);
    if banda == "crítico" {
        // Efecto + testigo + título: la gesta ya trae los tres, y el
        // testigo se refuerza con una reacción.
        push(&mut frases, &mut buffer, &mut usadas, Tipo::Banda, rng);
        push(&mut frases, &mut buffer, &mut usadas, Tipo::Reaccion, rng);
    }
    if banda == "pifia" {
        // Evento compuesto: nunca «fallaste»; el desastre se cuenta con
        // reacción y transición.
        push(&mut frases, &mut buffer, &mut usadas, Tipo::Banda, rng);
        push(&mut frases, &mut buffer, &mut usadas, Tipo::Reaccion, rng);
        push(&mut frases, &mut buffer, &mut usadas, Tipo::Transicion, rng);
    }
    if banda == "parcial" {
        // Objetivo con coste.
        push(&mut frases, &mut buffer, &mut usadas, Tipo::Banda, rng);
    }
    push(&mut frases, &mut buffer, &mut usadas, Tipo::Reaccion, rng);

    // Relleno hasta el presupuesto de palabras, alternando tipos con
    // entorno cada cuatro frases y diálogos nunca seguidos de más de dos.
    let mut dialogos_seguidos = 0usize;
    while banks::palabras(&texto(&frases)) < OBJETIVO_MIN {
        let tipo = if frases.len() % 4 == 3 {
            Tipo::Entorno
        } else if dialogos_seguidos >= 2 {
            Tipo::Transicion
        } else if frases.len() % 3 == 0 {
            Tipo::Dialogo
        } else if frases.len() % 3 == 1 {
            Tipo::Reaccion
        } else {
            Tipo::Transicion
        };
        if tipo == Tipo::Dialogo {
            dialogos_seguidos += 1;
        } else {
            dialogos_seguidos = 0;
        }
        push(&mut frases, &mut buffer, &mut usadas, tipo, rng);
        if frases.len() > 40 {
            break;
        }
    }

    // Ajuste fino: recorta relleno por encima del máximo, jamás la acción
    // ni la banda.
    while banks::palabras(&texto(&frases)) > OBJETIVO_MAX {
        if let Some(i) = frases
            .iter()
            .rposition(|(t, _)| matches!(t, Tipo::Transicion | Tipo::Reaccion))
        {
            frases.remove(i);
        } else {
            break;
        }
    }

    // Gancho final (cierre sin pregunta, Anexo C).
    push(&mut frases, &mut buffer, &mut usadas, Tipo::Gancho, rng);

    // Anexo C: entorno cada cuatro beats. El reparto round-robin puede
    // dejar ventanas sin entorno: se sustituye una frase de relleno del
    // beat infractor por una de ambiente (el tipo cuenta en el beat).
    {
        let b = beats_objetivo;
        for _ in 0..(b + 4) {
            let mut beat_entorno = vec![false; b];
            for (i, (tipo, _)) in frases.iter().enumerate() {
                if *tipo == Tipo::Entorno {
                    beat_entorno[i % b] = true;
                }
            }
            let hueco = (0..b.saturating_sub(3)).find(|&s| {
                !(beat_entorno[s] || beat_entorno[s + 1] || beat_entorno[s + 2] || beat_entorno[s + 3])
            });
            let Some(s) = hueco else { break };
            let mut colocado = false;
            for t in [s + 1, s + 2, s + 3, s] {
                let Some(i) = frases.iter().enumerate().find_map(|(i, (tipo, _))| {
                    if i % b == t
                        && matches!(tipo, Tipo::Transicion | Tipo::Reaccion | Tipo::Dialogo)
                    {
                        Some(i)
                    } else {
                        None
                    }
                }) else {
                    continue;
                };
                let nueva = escoger(
                    banco_por_tipo(Tipo::Entorno, banda),
                    Tipo::Entorno,
                    rng,
                    &buffer_base,
                    &aperturas_previas,
                    &mut usadas,
                );
                frases[i] = (Tipo::Entorno, nueva);
                colocado = true;
                break;
            }
            if !colocado {
                break;
            }
        }
    }

    // Reparación anti-reciclado (Anexo H): la escena medida contra el
    // buffer de las escenas previas debe bajar del 4 %. Se mide sobre el
    // texto final (orden de beats, el mismo que verá el test) y se sustituye
    // la frase cuyo quitar más reciclado ahorra, por candidatas nuevas.
    let medir_final = |frases: &[(Tipo, String)]| -> f64 {
        let texto_final = agrupar(frases.to_vec(), beats_objetivo)
            .iter()
            .map(|b| b.texto.as_str())
            .collect::<Vec<_>>()
            .join("\n\n");
        antirep::reciclado(&texto_final, &buffer_base)
    };
    for _ in 0..12 {
        let base = medir_final(&frases);
        if base <= antirep::TECHO_TRIGRAMAS {
            break;
        }
        let mut peor: Option<usize> = None;
        let mut mejor_ganancia = 0.0f64;
        for i in 0..frases.len() {
            let mut sin = frases.clone();
            sin.remove(i);
            let ganancia = base - medir_final(&sin);
            if ganancia > mejor_ganancia {
                mejor_ganancia = ganancia;
                peor = Some(i);
            }
        }
        let Some(i) = peor else { break };
        let tipo = frases[i].0;
        frases[i].1 = if tipo == Tipo::Accion {
            frase_accion(accion, rng, &buffer_base)
        } else {
            let banco: &'static [String] = if tipo == Tipo::Dialogo && rng.range(2) == 1 {
                &banks::VOCES[..]
            } else {
                banco_por_tipo(tipo, banda)
            };
            let nueva = escoger(banco, tipo, rng, &buffer_base, &aperturas_previas, &mut usadas);
            if tipo == Tipo::Dialogo {
                vestir_voz(&nueva, run, rng)
            } else {
                nueva
            }
        };
    }

    // Agrupación en beats (capa 1): reparto equilibrado de frases.
    agrupar(frases, beats_objetivo)
}

fn texto(frases: &[(Tipo, String)]) -> String {
    frases
        .iter()
        .map(|(_, f)| f.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

fn agrupar(frases: Vec<(Tipo, String)>, beats: usize) -> Vec<Beat> {
    let mut salida: Vec<(Vec<Tipo>, Vec<String>)> = vec![(Vec::new(), Vec::new()); beats];
    for (i, (tipo, f)) in frases.into_iter().enumerate() {
        salida[i % beats].0.push(tipo);
        salida[i % beats].1.push(f);
    }
    salida
        .into_iter()
        .filter(|(_, f)| !f.is_empty())
        .map(|(tipos, texto)| Beat {
            texto: texto.join(" "),
            tipos,
        })
        .collect()
}
