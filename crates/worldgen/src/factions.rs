//! Facciones y conflictos del mundo (Anexo K).
//!
//! Siete facciones con objetivo, método, recurso y grieta interna. Los
//! conflictos conectan facciones concretas y derivan de los seis ejes de
//! tensión. Todo el azar se inyecta por `Rng`.

use lv_engine::game::rng::Rng;

use crate::lexicon;

/// Arquetipos de elenco reutilizados como identidad social de las facciones.
pub const ARQUETIPOS: [&str; 24] = [
    "el Anfitrión",
    "la Guardiana",
    "el Cronista",
    "la Mercader",
    "el Renegado",
    "la Curandera",
    "el Farero",
    "la Adivina",
    "el Cobrador",
    "la Huésped",
    "el Mecánico",
    "la Extraviada",
    "el Juez",
    "la Tejedora",
    "el Explorador",
    "la Silente",
    "el Jugador",
    "la Heredera",
    "el Ermitaño",
    "la Pródiga",
    "el Testigo",
    "la Fundadora",
    "el Falsario",
    "la Última",
];

/// Los seis ejes de conflicto del mundo.
pub const EJES: [&str; 6] = [
    "territorio",
    "fe",
    "comercio",
    "sangre",
    "lealtad",
    "secreto",
];

const TIPOS: [&str; 10] = [
    "gremio",
    "orden",
    "casa noble",
    "banda",
    "culto",
    "consejo",
    "milicia",
    "sindicato",
    "academia",
    "clan",
];
const OBJETIVOS: [&str; 8] = [
    "controlar el paso entre las regiones",
    "recuperar el recurso que financió su fundación",
    "hacer cumplir una ley que el consejo ya no reconoce",
    "proteger a quienes quedaron fuera del pacto",
    "borrar una deuda heredada antes de la próxima estación",
    "conservar el monopolio de los mapas",
    "reunir a las familias separadas por la última guerra",
    "impedir que se revele el origen de su autoridad",
];
const METODOS: [&str; 8] = [
    "negocia garantías antes de mostrar fuerza",
    "compra testimonios y altera los registros",
    "ocupa rutas durante las horas de menor vigilancia",
    "ofrece refugio a cambio de obediencia pública",
    "intercambia favores mediante mensajeros anónimos",
    "convoca asambleas y demora las decisiones",
    "protege un oficio que las otras facciones necesitan",
    "presiona a sus rivales con una deuda verificable",
];
const RECURSOS: [&str; 8] = [
    "el único embarcadero que permanece abierto",
    "un archivo con títulos de propiedad originales",
    "las canteras de piedra azul del valle",
    "una red de mensajeros en tres regiones",
    "el derecho de cobrar peaje en el puente antiguo",
    "semillas capaces de crecer en suelo salobre",
    "un taller que repara instrumentos de navegación",
    "el registro de todas las deudas sin saldar",
];
const GRIETAS: [&str; 8] = [
    "la sucesión divide a sus dos ramas principales",
    "su tesorera oculta el coste real del pacto",
    "los miembros jóvenes rechazan el método de sus mayores",
    "el recurso que la sostiene está menguando",
    "su portavoz negocia en secreto con un rival",
    "una promesa antigua contradice su objetivo actual",
    "la mitad de sus aliados desconoce quién toma las decisiones",
    "su última victoria dejó una deuda moral sin resolver",
];
const LEMAS: [&str; 8] = [
    "lo pactado se cumple",
    "el precio lo pone quien puede",
    "quien guarda el secreto manda",
    "primero la casa",
    "nada se hereda sin sangre",
    "la memoria también es territorio",
    "toda deuda vuelve",
    "el silencio también firma",
];

/// Facción del mundo con los cuatro campos estructurales obligatorios.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Faccion {
    pub id: String,
    pub nombre: String,
    pub tipo: String,
    pub arquetipo: String,
    pub objetivo: String,
    pub metodo: String,
    pub recurso: String,
    pub grieta: String,
    pub lema: String,
    pub poder: u8,
}

/// Agravio activo entre dos facciones, con detonante y plazo de resolución.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflicto {
    pub eje: String,
    pub a: String,
    pub b: String,
    pub detonante: String,
    pub escalamiento: u8,
    pub plazo_turnos: u16,
    pub activo: bool,
}

/// Genera una facción determinista, dotada de objetivo, método, recurso y grieta.
pub fn faccion(rng: &mut Rng, i: usize) -> Faccion {
    let mut r = rng.fork(&format!("facc:{i}"));
    let fam = lexicon::familia(&mut r);
    let arquetipo = ARQUETIPOS[(i * 2 + (r.range(2) as usize)) % ARQUETIPOS.len()];
    Faccion {
        id: format!("f{i}"),
        nombre: format!("{} de {}", arquetipo, lexicon::toponimo(&mut r, fam)),
        tipo: TIPOS[r.range(TIPOS.len() as u32) as usize].to_string(),
        arquetipo: arquetipo.to_string(),
        objetivo: OBJETIVOS[r.range(OBJETIVOS.len() as u32) as usize].to_string(),
        metodo: METODOS[r.range(METODOS.len() as u32) as usize].to_string(),
        recurso: RECURSOS[r.range(RECURSOS.len() as u32) as usize].to_string(),
        grieta: GRIETAS[r.range(GRIETAS.len() as u32) as usize].to_string(),
        lema: LEMAS[r.range(LEMAS.len() as u32) as usize].to_string(),
        poder: 20 + (r.range(81) as u8),
    }
}

/// Genera siete facciones (dentro del intervalo contractual 5–9).
pub fn facciones(rng: &mut Rng) -> Vec<Faccion> {
    (0..7).map(|i| faccion(rng, i)).collect()
}

/// Conflictos con detonantes concretos; al menos dos agravios siguen activos.
pub fn conflictos(facciones: &[Faccion], rng: &mut Rng) -> Vec<Conflicto> {
    if facciones.len() < 2 {
        return Vec::new();
    }
    EJES.iter()
        .enumerate()
        .map(|(i, eje)| {
            let mut r = rng.fork(&format!("conf:{i}"));
            let n = facciones.len();
            let a = r.range(n as u32) as usize;
            let mut b = r.range(n as u32) as usize;
            if b == a {
                b = (b + 1) % n;
            }
            let detonante = match *eje {
                "territorio" => format!(
                    "{} cerró la ruta que {} usa para abastecerse",
                    facciones[a].nombre, facciones[b].nombre
                ),
                "fe" => format!(
                    "{} prohibió la ceremonia que {} considera legítima",
                    facciones[a].nombre, facciones[b].nombre
                ),
                "comercio" => format!(
                    "{} retuvo el cargamento que {} necesita",
                    facciones[a].nombre, facciones[b].nombre
                ),
                "sangre" => format!(
                    "un heredero de {} fue acusado por la casa de {}",
                    facciones[a].nombre, facciones[b].nombre
                ),
                "lealtad" => format!(
                    "un aliado de {} cambió de bando ante {}",
                    facciones[a].nombre, facciones[b].nombre
                ),
                _ => format!(
                    "{} conserva la prueba que podría desacreditar a {}",
                    facciones[a].nombre, facciones[b].nombre
                ),
            };
            Conflicto {
                eje: (*eje).to_string(),
                a: facciones[a].id.clone(),
                b: facciones[b].id.clone(),
                detonante,
                escalamiento: 1 + (r.range(6) as u8),
                plazo_turnos: 8 + (r.range(25) as u16),
                activo: i < 2 || r.range(3) != 0,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn veinticuatro_arquetipos_y_seis_ejes() {
        assert_eq!(ARQUETIPOS.len(), 24);
        assert_eq!(EJES.len(), 6);
    }

    #[test]
    fn facciones_y_conflictos_deterministas_y_completos() {
        let mut a = Rng::from_str("facc:prueba");
        let mut b = Rng::from_str("facc:prueba");
        let fa = facciones(&mut a);
        let fb = facciones(&mut b);
        assert_eq!(fa, fb);
        assert!((5..=9).contains(&fa.len()));
        assert!(fa.iter().all(|f| !f.objetivo.is_empty()
            && !f.metodo.is_empty()
            && !f.recurso.is_empty()
            && !f.grieta.is_empty()));
        let ca = conflictos(&fa, &mut a);
        let cb = conflictos(&fb, &mut b);
        assert_eq!(ca, cb);
        assert!(ca.iter().filter(|c| c.activo).count() >= 2);
        assert!(ca.iter().all(|c| c.plazo_turnos > 0 && c.a != c.b));
    }
}
