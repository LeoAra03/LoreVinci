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
use crate::geography::{self, Lugar};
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
    /// Tópico desconocido.
    TopicoDesconocido,
}

/// Personaje del borrador, convertible al `Character` del motor.
#[derive(Debug, Clone, PartialEq)]
pub struct Personaje {
    pub id: String,
    pub nombre: String,
    pub rol: String,
    pub registro: String,
    pub tic: String,
    pub temor: String,
    pub deseo: String,
    pub secreto: String,
    pub impulso: f64,
}

const REGISTROS: [&str; 6] = ["solemne", "cortante", "nervioso", "meloso", "teatral", "absurdo"];
const ROLES: [&str; 4] = ["anfitrión", "custodio", "intermediario", "testigo"];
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
    Personaje {
        id: format!("p{i}"),
        nombre: crate::lexicon::nombre(&mut r, fam),
        rol: ROLES[r.range(ROLES.len() as u32) as usize].to_string(),
        registro: REGISTROS[r.range(REGISTROS.len() as u32) as usize].to_string(),
        tic: TICS[r.range(TICS.len() as u32) as usize].to_string(),
        temor: format!("que la {clave} se acabe"),
        deseo: DESEOS[r.range(DESEOS.len() as u32) as usize].to_string(),
        secreto: SECRETOS[r.range(SECRETOS.len() as u32) as usize].to_string(),
        impulso: 0.2 + r.f64() * 0.6,
    }
}

/// Genera los cuatro personajes del mundo.
pub fn elenco(topico: &Topico, rng: &mut Rng) -> Vec<Personaje> {
    (0..4).map(|i| personaje(topico, rng, i)).collect()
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
pub struct Borrador {
    pub topico: &'static Topico,
    pub semilla: String,
    pub titulo: String,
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
        Borrador {
            topico,
            semilla: semilla.to_string(),
            titulo: topico.titulo.to_string(),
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
            Seccion::Lugares => self.lugares[i] = geography::lugar(topico, &mut r, i),
            Seccion::Elenco => self.elenco[i] = personaje(topico, &mut r, i),
            Seccion::Facciones => self.facciones[i] = factions::faccion(&mut r, i),
            Seccion::Leyes => self.leyes[i].texto = ley(&mut r, topico, i),
            Seccion::Hitos => self.hitos[i] = history::hito(topico, &mut r, i),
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
            Seccion::Lugares => self.lugares[i].nombre = valor.to_string(),
            Seccion::Elenco => self.elenco[i].nombre = valor.to_string(),
            Seccion::Facciones => self.facciones[i].nombre = valor.to_string(),
            Seccion::Leyes => self.leyes[i].texto = valor.to_string(),
            Seccion::Hitos => self.hitos[i].texto = valor.to_string(),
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
        let mapa_svg = geography::mapa_svg(&self.lugares, &self.titulo);
        // Investigación local: sin corpus ni caché vigente, `sin_fuentes`.
        let fuentes = crate::research::wiki(self.topico.titulo, &crate::research::Cache::nueva(), 0);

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
                at: h.era as i64 + 1,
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
            premise: self.topico.premisa.to_string(),
            genre: self.topico.genero.to_string(),
            palette: self.topico.paleta.iter().map(|s| s.to_string()).collect(),
            laws: self.leyes.iter().map(|l| l.texto.clone()).collect(),
            places: self.lugares.iter().map(|l| l.nombre.clone()).collect(),
            clocks: vec![
                Clock { key: "presion".into(), n: 0, max: 6 },
                Clock { key: "deuda".into(), n: 0, max: 4 },
            ],
            cast,
            events,
        };
        let mut run = Run::new(&self.titulo, world, jugador, Mode::Play);

        // Sellado de canon con verificación de coherencia (fork "repair").
        let mut piezas: Vec<(String, u8)> = Vec::new();
        for l in &self.leyes {
            piezas.push((l.texto.clone(), 3));
        }
        for h in &self.hitos {
            piezas.push((h.texto.clone(), 2));
        }
        for f in &self.facciones {
            piezas.push((format!("{} sostiene que {}.", f.nombre, f.lema), 2));
        }
        for e in &self.ontologia {
            piezas.push((format!("En este mundo hay {} que {}.", e.nombre, e.rasgo), 2));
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
                        let idx = (rep.range(3)) as usize;
                        intento = ley(&mut rep, topico, idx);
                    }
                }
            }
            if !fijado {
                avisos.push(format!("pieza omitida por incoherencia: {texto}"));
            }
        }

        let sellado = sellado_hash(&run);
        Compilado {
            run,
            lugares: self.lugares,
            facciones: self.facciones,
            conflictos,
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
    pub lugares: Vec<Lugar>,
    pub facciones: Vec<Faccion>,
    pub conflictos: Vec<Conflicto>,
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
        pitch: 0.3 + rng.f64() as f32 * 0.6,
        rate: 0.85 + rng.f64() as f32 * 0.4,
        portrait: rng.next_u32() as u64,
        ..Default::default()
    };
    mind::ensure_agenda(&mut c);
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
