//! Sellado de canon jugable (§6, Anexo K).
//!
//! El borrador de un mundo admite las cuatro operaciones del contrato:
//! **fijar** (una pieza fijada no se reroldea ni se descarta), **reroldar**
//! (regenera la pieza con `rng.fork("reroll")`), **editar** (valor manual)
//! y **descartar** (quita la pieza). Al **sellar**, la coherencia se
//! verifica contra el canon: una pieza incoherente se regenera una vez con
//! `rng.fork("repair")` y, si aún contradice, se omite con aviso.

use std::collections::{HashMap, HashSet};

use lv_engine::game::model::{Clock, Event, Mode, Run, Traits, World};
use lv_engine::game::rng::Rng;
use lv_engine::game::{canon, mind};

use crate::factions::{self, Conflicto, Faccion};
use crate::geography::{self, Lugar, Rio};
use crate::history::{self, Hito};
use crate::ontology::{self, Ente};
use crate::topic::{self, Topico};

/// Sección editable del borrador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seccion {
    Lugares,
    Elenco,
    Facciones,
    Leyes,
    Hitos,
}

/// Errores de las operaciones del borrador (nunca pánico).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// No existe la pieza.
    NoEncontrado,
    /// La pieza está fijada y no admite esa operación.
    Fijado,
    /// Tópico desconocido o vacío.
    TopicoDesconocido,
    /// La entrada excede el límite de tópico libre.
    EntradaDemasiadoLarga,
    /// La sección alcanzaría menos elementos que el mínimo del contrato.
    MinimoRequerido,
}

/// Personaje del borrador, convertible al `Character` del motor.
#[derive(Debug, Clone, PartialEq)]
pub struct Personaje {
    pub id: String,
    pub nombre: String,
    pub rol: String,
    pub arquetipo: String,
    pub faccion_id: String,
    pub agenda: [String; 3],
    pub registro: String,
    pub tic: String,
    pub temor: String,
    pub deseo: String,
    pub secreto: String,
    pub impulso: f64,
}

/// Vínculo previo entre dos personajes del elenco.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relacion {
    pub a_id: String,
    pub b_id: String,
    pub tipo: String,
    pub descripcion: String,
    pub fuerza: i8,
}

const REGISTROS: [&str; 6] = [
    "solemne", "cortante", "nervioso", "meloso", "teatral", "absurdo",
];
const ARQUETIPOS_ELENCO: [&str; 24] = [
    "guardián",
    "mercader",
    "erudito",
    "desertor",
    "sanadora",
    "cazador",
    "noble caído",
    "recaudador",
    "contrabandista",
    "escriba",
    "herrero",
    "huérfano",
    "capitán",
    "vidente",
    "verdugo",
    "juglar",
    "alquimista",
    "prestamista",
    "vigía",
    "sepulturero",
    "proscrito",
    "sacerdotisa",
    "cartógrafo",
    "archivero",
];
const AGENDAS: [[&str; 3]; 8] = [
    [
        "localizar la deuda original",
        "convencer a un aliado de declarar",
        "decidir qué prueba entregar",
    ],
    [
        "asegurar el recurso escaso",
        "negociar una ruta alternativa",
        "cobrar una promesa pendiente",
    ],
    [
        "descifrar el registro más antiguo",
        "comparar dos versiones de la historia",
        "publicar la prueba sin revelar su fuente",
    ],
    [
        "ocultar su rastro",
        "encontrar a quien lo denunció",
        "elegir entre volver o desaparecer",
    ],
    [
        "atender a quien quedó fuera del pacto",
        "conseguir suministros",
        "revelar el precio de su ayuda",
    ],
    [
        "seguir las señales del terreno",
        "averiguar quién alteró el mapa",
        "guiar a un rival hasta la frontera",
    ],
    [
        "trazar una ruta segura",
        "probar que el río cambió de curso",
        "entregar el mapa a una facción",
    ],
    [
        "proteger el archivo",
        "descubrir quién retiró una página",
        "decidir qué secreto merece sobrevivir",
    ],
];
const TICS: [&str; 8] = [
    "se toca la sien",
    "cuenta hasta tres antes de hablar",
    "mira a otro lado al mentir",
    "ordena lo que tiene cerca",
    "baja la voz al final",
    "sonríe con la boca cerrada",
    "golpea el suelo con el pie",
    "muerde el borde de un papel",
];
const DESEOS: [&str; 6] = [
    "que la cosa vuelva a tener sentido",
    "salir de aquí con las manos llenas",
    "que alguien lo recuerde bien",
    "cobrar lo pactado",
    "ser el último en enterarse",
    "que nada cambie más",
];
const SECRETOS: [&str; 6] = [
    "sabe de dónde viene todo esto",
    "ha vendido algo que no era suyo",
    "vio lo que pasó la primera vez",
    "no es quien dice ser",
    "guarda la prueba de que todo es falso",
    "conoce el precio real de la cosa",
];

const LEYES: [&str; 8] = [
    "Todo lo que entra en {} se cuenta dos veces.",
    "Nadie cruza {} sin dejar algo atrás.",
    "El precio de {} lo pone quien lo pierde.",
    "Nunca se cobra dos veces por lo mismo en {}.",
    "Quien nombra {} a la intemperie lo pierde.",
    "Las deudas de {} se pagan en la misma moneda.",
    "{} no admite testigos de oficio.",
    "Todo acuerdo sobre {} caduca al amanecer.",
];

const ESTRUCTURA_LEY: [&str; 4] = [
    "Antes de {} solo había silencio.",
    "La fundación de {} se firmó sin acta.",
    "El primer acuerdo de {} se rompió en público.",
    "Desde {} las cuentas no cuadran.",
];

/// Genera un personaje determinista del tópico.
pub fn personaje(topico: &Topico, rng: &mut Rng, i: usize) -> Personaje {
    let mut r = rng.fork(&format!("elenco:{i}"));
    let fam = crate::lexicon::familia(&mut r);
    let clave = topico.claves[i % topico.claves.len()];
    let agenda_idx = i % AGENDAS.len();
    let arquetipo = ARQUETIPOS_ELENCO[i % ARQUETIPOS_ELENCO.len()];
    Personaje {
        id: format!("p{i}"),
        nombre: crate::lexicon::nombre(&mut r, fam),
        rol: arquetipo.to_string(),
        arquetipo: arquetipo.to_string(),
        faccion_id: format!("f{}", i % 7),
        agenda: AGENDAS[agenda_idx].map(|s| s.to_string()),
        registro: REGISTROS[r.range(REGISTROS.len() as u32) as usize].to_string(),
        tic: TICS[r.range(TICS.len() as u32) as usize].to_string(),
        temor: format!("que la {clave} se acabe"),
        deseo: DESEOS[r.range(DESEOS.len() as u32) as usize].to_string(),
        secreto: SECRETOS[r.range(SECRETOS.len() as u32) as usize].to_string(),
        impulso: 0.2 + r.f64() * 0.6,
    }
}

/// Genera ocho personajes, cada uno ligado a una facción y con agenda de tres pasos.
pub fn elenco(topico: &Topico, rng: &mut Rng) -> Vec<Personaje> {
    (0..8).map(|i| personaje(topico, rng, i)).collect()
}

/// Relaciones iniciales en una red conectada, todas con una causa explícita.
pub fn relaciones(elenco: &[Personaje], rng: &mut Rng) -> Vec<Relacion> {
    const TIPOS: [&str; 5] = [
        "deuda",
        "parentesco",
        "rivalidad",
        "protección",
        "secreto compartido",
    ];
    (0..elenco.len())
        .map(|i| {
            let mut r = rng.fork(&format!("relacion:{i}"));
            let a = &elenco[i];
            let b = &elenco[(i + 1) % elenco.len().max(1)];
            let tipo = TIPOS[r.range(TIPOS.len() as u32) as usize];
            Relacion {
                a_id: a.id.clone(),
                b_id: b.id.clone(),
                tipo: tipo.to_string(),
                descripcion: format!(
                    "{} y {} comparten una relación de {} que ninguna facción conoce completa",
                    a.nombre, b.nombre, tipo
                ),
                fuerza: (r.range(101) as i8) - 50,
            }
        })
        .collect()
}

fn ley(rng: &mut Rng, topico: &Topico, i: usize) -> String {
    let mut r = rng.fork(&format!("leyes:{i}"));
    let clave = topico.claves[i % topico.claves.len()];
    if i % 2 == 0 {
        LEYES[r.range(LEYES.len() as u32) as usize].replace("{}", clave)
    } else {
        ESTRUCTURA_LEY[r.range(ESTRUCTURA_LEY.len() as u32) as usize].replace("{}", clave)
    }
}

/// Ley del mundo en el borrador, con id estable para las operaciones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ley {
    pub id: String,
    pub texto: String,
}

/// Borrador de mundo: las piezas generadas, sus fijados y sus ediciones.
#[derive(Clone)]
pub struct Borrador {
    pub topico: &'static Topico,
    pub semilla: String,
    pub titulo: String,
    pub premisa: String,
    pub genero: String,
    pub epoca: String,
    pub dominios: Vec<String>,
    pub lugares: Vec<Lugar>,
    pub elenco: Vec<Personaje>,
    pub facciones: Vec<Faccion>,
    pub leyes: Vec<Ley>,
    pub hitos: Vec<Hito>,
    pub ontologia: Vec<Ente>,
    pub fijados: HashSet<String>,
    pub contador_rerolls: u32,
}

impl Borrador {
    /// Carga inicial del borrador: todas las piezas derivan del mismo
    /// maestro determinista `worldgen:{semilla}:{tópico}`.
    pub fn nuevo(topico: &'static Topico, semilla: &str) -> Self {
        let mut maestro = Rng::from_str(&format!("worldgen:{semilla}:{}", topico.id));
        let mut leyes = Vec::new();
        for i in 0..3 {
            leyes.push(Ley {
                id: format!("y{i}"),
                texto: ley(&mut maestro, topico, i),
            });
        }
        let clasificacion = topic::clasificar(&format!(
            "{} {} {}",
            topico.titulo, topico.premisa, topico.genero
        ));
        Borrador {
            topico,
            semilla: semilla.to_string(),
            titulo: topico.titulo.to_string(),
            premisa: topico.premisa.to_string(),
            genero: clasificacion.genero,
            epoca: clasificacion.epoca,
            dominios: clasificacion.dominios,
            lugares: geography::lugares(topico, &mut maestro),
            elenco: elenco(topico, &mut maestro),
            facciones: factions::facciones(&mut maestro),
            leyes,
            hitos: history::relato(topico, &mut maestro),
            ontologia: ontology::construir(topico, &mut maestro),
            fijados: HashSet::new(),
            contador_rerolls: 0,
        }
    }

    /// Posición de una pieza por id estable (inmune a descartes).
    fn pos(&self, seccion: Seccion, id: &str) -> Option<usize> {
        match seccion {
            Seccion::Lugares => self.lugares.iter().position(|x| x.id == id),
            Seccion::Elenco => self.elenco.iter().position(|x| x.id == id),
            Seccion::Facciones => self.facciones.iter().position(|x| x.id == id),
            Seccion::Leyes => self.leyes.iter().position(|x| x.id == id),
            Seccion::Hitos => self.hitos.iter().position(|x| x.id == id),
        }
    }

    /// Fija una pieza: no se reroldea ni se descarta.
    pub fn fijar(&mut self, seccion: Seccion, id: &str) -> Result<(), Error> {
        if self.pos(seccion, id).is_none() {
            return Err(Error::NoEncontrado);
        }
        self.fijados.insert(id.to_string());
        Ok(())
    }

    /// Libera una pieza previamente fijada para volver a editarla o rerollearla.
    pub fn desfijar(&mut self, seccion: Seccion, id: &str) -> Result<(), Error> {
        if self.pos(seccion, id).is_none() {
            return Err(Error::NoEncontrado);
        }
        self.fijados.remove(id);
        Ok(())
    }

    /// Reroldea una pieza con `rng.fork("reroll")`. Las fijadas no se tocan.
    pub fn reroldar(&mut self, seccion: Seccion, id: &str) -> Result<(), Error> {
        if self.fijados.contains(id) {
            return Err(Error::Fijado);
        }
        let Some(i) = self.pos(seccion, id) else {
            return Err(Error::NoEncontrado);
        };
        self.contador_rerolls += 1;
        let mut r = Rng::from_str(&format!("worldgen:{}:{}", self.semilla, self.topico.id))
            .fork(&format!("reroll:{id}:{}", self.contador_rerolls));
        let topico = self.topico;
        match seccion {
            Seccion::Lugares => {
                self.lugares[i] = geography::lugar(topico, &mut r, i);
            }
            Seccion::Elenco => {
                self.elenco[i] = personaje(topico, &mut r, i);
            }
            Seccion::Facciones => {
                self.facciones[i] = factions::faccion(&mut r, i);
            }
            Seccion::Leyes => {
                self.leyes[i].texto = ley(&mut r, topico, i);
            }
            Seccion::Hitos => {
                self.hitos[i] = history::hito(topico, &mut r, i);
            }
        }
        Ok(())
    }

    /// Edita el valor principal de una pieza (nombre o texto).
    pub fn editar(&mut self, seccion: Seccion, id: &str, valor: &str) -> Result<(), Error> {
        if self.fijados.contains(id) {
            return Err(Error::Fijado);
        }
        let Some(i) = self.pos(seccion, id) else {
            return Err(Error::NoEncontrado);
        };
        match seccion {
            Seccion::Lugares => {
                self.lugares[i].nombre = valor.to_string();
            }
            Seccion::Elenco => {
                self.elenco[i].nombre = valor.to_string();
            }
            Seccion::Facciones => {
                self.facciones[i].nombre = valor.to_string();
            }
            Seccion::Leyes => {
                self.leyes[i].texto = valor.to_string();
            }
            Seccion::Hitos => {
                self.hitos[i].texto = valor.to_string();
            }
        }
        Ok(())
    }

    /// Descarta una pieza. Las fijadas no se descartan.
    pub fn descartar(&mut self, seccion: Seccion, id: &str) -> Result<(), Error> {
        if self.fijados.contains(id) {
            return Err(Error::Fijado);
        }
        let Some(i) = self.pos(seccion, id) else {
            return Err(Error::NoEncontrado);
        };
        let (len, minimum) = match seccion {
            Seccion::Lugares => (self.lugares.len(), 5),
            Seccion::Elenco => (self.elenco.len(), 8),
            Seccion::Facciones => (self.facciones.len(), 5),
            Seccion::Leyes => (self.leyes.len(), 1),
            Seccion::Hitos => (self.hitos.len(), 5),
        };
        if len <= minimum {
            return Err(Error::MinimoRequerido);
        }
        let faction_id = (seccion == Seccion::Facciones).then(|| self.facciones[i].id.clone());
        match seccion {
            Seccion::Lugares => {
                self.lugares.remove(i);
            }
            Seccion::Elenco => {
                self.elenco.remove(i);
            }
            Seccion::Facciones => {
                self.facciones.remove(i);
            }
            Seccion::Leyes => {
                self.leyes.remove(i);
            }
            Seccion::Hitos => {
                self.hitos.remove(i);
            }
        }
        if let Some(removed) = faction_id {
            let replacement = self
                .facciones
                .first()
                .map(|f| f.id.clone())
                .unwrap_or_default();
            for character in &mut self.elenco {
                if character.faccion_id == removed {
                    character.faccion_id = replacement.clone();
                }
            }
        }
        Ok(())
    }

    /// Sella el borrador en canon jugable. La coherencia se verifica contra
    /// el canon del motor: una pieza incoherente se regenera una vez con
    /// `rng.fork("repair")` y, si aún contradice, se omite con aviso.
    pub fn sellar(self, jugador: &str) -> Compilado {
        let mut maestro = Rng::from_str(&format!("worldgen:{}:{}", self.semilla, self.topico.id));
        let mut reparaciones = 0u32;
        let mut avisos = Vec::new();

        // Conflicto derivado de las facciones presentes (Anexo K 6×6).
        let conflictos = factions::conflictos(&self.facciones, &mut maestro);
        let rios = geography::rios(&self.lugares);
        let mapa_svg = geography::mapa_svg_con_rios(&self.lugares, &rios, &self.titulo);
        let relaciones = relaciones(&self.elenco, &mut maestro);
        // Investigación local: sin corpus ni caché vigente, `sin_fuentes`.
        let fuentes = crate::research::wiki(&self.premisa, &crate::research::Cache::nueva(), 0);

        let mut cast = Vec::new();
        for (i, p) in self.elenco.iter().enumerate() {
            let mut r = maestro.fork(&format!("cast:{i}"));
            cast.push(a_character(p, &mut r));
        }
        let events = self
            .hitos
            .iter()
            .enumerate()
            .map(|(i, h)| Event {
                at: h.anio as i64,
                place: self
                    .lugares
                    .get(i % self.lugares.len().max(1))
                    .map(|l| l.nombre.clone())
                    .unwrap_or_default(),
                text: h.texto.clone(),
                impact: h.impacto,
                source: "historia".to_string(),
            })
            .collect();

        let world = World {
            id: topic::normalizar(self.topico.id),
            title: self.titulo.clone(),
            premise: self.premisa.clone(),
            genre: self.genero.clone(),
            palette: self.topico.paleta.iter().map(|s| s.to_string()).collect(),
            laws: self.leyes.iter().map(|l| l.texto.clone()).collect(),
            places: self.lugares.iter().map(|l| l.nombre.clone()).collect(),
            clocks: {
                let mut clocks = vec![
                    Clock {
                        key: "presion".into(),
                        n: 0,
                        max: 6,
                    },
                    Clock {
                        key: "deuda".into(),
                        n: 0,
                        max: 4,
                    },
                ];
                for (i, conflicto) in conflictos.iter().filter(|c| c.activo).take(2).enumerate() {
                    clocks.push(Clock {
                        key: format!("agravio:{}:{}", conflicto.a, i),
                        n: 0,
                        max: 6,
                    });
                }
                clocks
            },
            cast,
            events,
        };
        let mut run = Run::new(&self.titulo, world, jugador, Mode::Play);
        let semilla_run = lv_engine::game::rng::hash(&format!(
            "worldgen:{}:{}:{}:{}",
            self.semilla, self.topico.id, self.titulo, self.premisa
        ));
        run.seed = semilla_run;
        run.id = lv_engine::game::rng::token(semilla_run);

        // Sellado de canon con verificación de coherencia (fork "repair").
        let mut piezas: Vec<(String, u8)> = Vec::new();
        for l in &self.leyes {
            piezas.push((l.texto.clone(), 3));
        }
        for h in &self.hitos {
            piezas.push((h.texto.clone(), 2));
        }
        for f in &self.facciones {
            piezas.push((
                format!(
                    "{} busca {} mediante {}; controla {} y su grieta interna es {}.",
                    f.nombre, f.objetivo, f.metodo, f.recurso, f.grieta
                ),
                2,
            ));
        }
        for e in &self.ontologia {
            piezas.push((
                format!("En este mundo hay {} que {}.", e.nombre, e.rasgo),
                2,
            ));
        }
        for (texto, peso) in piezas {
            let mut intento = texto.clone();
            let mut fijado = false;
            for turno in 0..2u32 {
                match canon::assert(&mut run, &intento, peso, false) {
                    Ok(_) => {
                        fijado = true;
                        break;
                    }
                    Err(_) => {
                        // Incoherente: se regenera la pieza con fork("repair").
                        reparaciones += 1;
                        let mut rep = maestro.fork(&format!("repair:{turno}:{intento}"));
                        let topico = self.topico;
                        let idx = rep.range(3) as usize;
                        intento = ley(&mut rep, topico, idx);
                    }
                }
            }
            if !fijado {
                avisos.push(format!("pieza omitida por incoherencia: {texto}"));
            }
        }

        let lugar_inicio = self
            .lugares
            .first()
            .map(|l| l.nombre.as_str())
            .unwrap_or("el primer asentamiento");
        let apertura = format!(
            "{} despierta en {}. El agua desciende desde las tierras altas y la primera deuda del mundo sigue sin saldarse.",
            run.player,
            lugar_inicio
        );
        run.log_entry("narrador", "Narrador", &apertura, "narracion");
        for faccion in &self.facciones {
            let registro = format!(
                "{} [{}]: objetivo {}; método {}; recurso {}; grieta {}.",
                faccion.nombre,
                faccion.id,
                faccion.objetivo,
                faccion.metodo,
                faccion.recurso,
                faccion.grieta
            );
            run.log_entry("codex", "Facción", &registro, "faccion");
        }
        for personaje in &self.elenco {
            let registro = format!(
                "{} [{}] pertenece a {}. Agenda: {} → {} → {}.",
                personaje.nombre,
                personaje.id,
                personaje.faccion_id,
                personaje.agenda[0],
                personaje.agenda[1],
                personaje.agenda[2]
            );
            run.log_entry("codex", "Elenco", &registro, "personaje");
        }
        for vinculo in &relaciones {
            run.log_entry("codex", &vinculo.tipo, &vinculo.descripcion, "relacion");
        }
        // La obra recién compilada tiene una huella reproducible. El reloj de
        // pared pertenece a la capa de persistencia, nunca al pipeline puro.
        run.created = 0;
        run.updated = 0;
        for fact in &mut run.facts {
            fact.at = 0;
        }
        for entry in &mut run.log {
            entry.at = 0;
        }
        let sellado = sellado_hash(&run);
        Compilado {
            run,
            genero: self.genero,
            epoca: self.epoca,
            dominios: self.dominios,
            lugares: self.lugares,
            rios,
            facciones: self.facciones,
            conflictos,
            elenco: self.elenco,
            relaciones,
            ontologia: self.ontologia,
            hitos: self.hitos,
            mapa_svg,
            fuentes,
            sellado,
            reparaciones,
            avisos,
        }
    }
}

/// Mundo sellado y jugable: el `Run` más las piezas del Anexo K.
pub struct Compilado {
    pub run: Run,
    pub genero: String,
    pub epoca: String,
    pub dominios: Vec<String>,
    pub lugares: Vec<Lugar>,
    pub rios: Vec<Rio>,
    pub facciones: Vec<Faccion>,
    pub conflictos: Vec<Conflicto>,
    pub elenco: Vec<Personaje>,
    pub relaciones: Vec<Relacion>,
    pub ontologia: Vec<Ente>,
    pub hitos: Vec<Hito>,
    pub mapa_svg: String,
    pub fuentes: crate::research::Fuentes,
    pub sellado: u64,
    pub reparaciones: u32,
    pub avisos: Vec<String>,
}

fn a_character(p: &Personaje, rng: &mut Rng) -> lv_engine::game::model::Character {
    let mut c = lv_engine::game::model::Character {
        id: p.id.clone(),
        name: p.nombre.clone(),
        role: p.rol.clone(),
        traits: Traits {
            register: p.registro.clone(),
            tic: p.tic.clone(),
            want: p.deseo.clone(),
            fear: p.temor.clone(),
            secret: p.secreto.clone(),
            impulse: p.impulso,
        },
        onstage: true,
        alive: true,
        trust: 45,
        tension: 15,
        pitch: 0.3 + (rng.f64() as f32) * 0.6,
        rate: 0.85 + (rng.f64() as f32) * 0.4,
        portrait: rng.next_u32() as u64,
        ..Default::default()
    };
    mind::ensure_agenda(&mut c);
    c.agenda = p
        .agenda
        .iter()
        .map(|texto| lv_engine::game::model::Step {
            text: texto.clone(),
            done: false,
        })
        .collect();
    c
}

/// Hash FNV-1a 64 del canon jugable (título, premisa, leyes, lugares,
/// elenco, facciones e hitos): la huella del sellado.
pub fn sellado_hash(run: &Run) -> u64 {
    let mut partes: Vec<String> = Vec::new();
    partes.push(run.world.title.clone());
    partes.push(run.world.premise.clone());
    partes.extend(run.world.laws.iter().cloned());
    partes.extend(run.world.places.iter().cloned());
    partes.extend(run.world.cast.iter().map(|c| c.name.clone()));
    partes.extend(run.facts.iter().map(|f| f.text.clone()));
    let mut h: u64 = 0xcbf29ce484222325;
    for b in partes.join("\n").as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Mapa de ediciones aplicadas (para la capa de comandos).
pub fn ediciones(b: &Borrador) -> HashMap<String, usize> {
    let mut m = HashMap::new();
    m.insert("fijados".to_string(), b.fijados.len());
    m.insert("rerolls".to_string(), b.contador_rerolls as usize);
    m
}
