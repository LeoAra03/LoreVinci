//! Facciones y conflictos del mundo (Anexo K).
//!
//! Diez facciones nacidas de 24 arquetipos y seis conflictos activos: uno
//! por cada uno de los seis ejes del contrato, con escalamiento de 1 a 6
//! («conflictos 6×6»: seis ejes por seis niveles de escalamiento). Todo
//! determinista vía `Rng` inyectado.

use lv_engine::game::rng::Rng;

use crate::lexicon;

/// Los 24 arquetipos de facción (Anexo K).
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

/// Los seis ejes de conflicto (Anexo K).
pub const EJES: [&str; 6] = [
    "territorio",
    "fe",
    "comercio",
    "sangre",
    "lealtad",
    "secreto",
];

/// Facción del mundo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Faccion {
    pub id: String,
    pub nombre: String,
    pub arquetipo: String,
    pub lema: String,
    pub poder: u8,
}

/// Conflicto activo entre dos facciones en un eje, con escalamiento 1–6.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflicto {
    pub eje: String,
    pub a: String,
    pub b: String,
    pub escalamiento: u8,
}

const LEMAS: [&str; 8] = [
    "lo pactado se cumple",
    "el precio lo pone el que puede",
    "quien guarda el secreto manda",
    "primero la casa",
    "nada se hereda sin sangre",
    "la memoria es territorio",
    "toda deuda vuelve",
    "el silencio también firma",
];

/// Genera una facción (Anexo K).
pub fn faccion(rng: &mut Rng, i: usize) -> Faccion {
    let mut r = rng.fork(&format!("facc:{i}"));
    let fam = lexicon::familia(&mut r);
    let arquetipo = ARQUETIPOS[(i * 2 + r.range(2) as usize) % ARQUETIPOS.len()];
    Faccion {
        id: format!("f{i}"),
        nombre: format!("{} de {}", arquetipo, lexicon::toponimo(&mut r, fam)),
        arquetipo: arquetipo.to_string(),
        lema: LEMAS[r.range(LEMAS.len() as u32) as usize].to_string(),
        poder: 1 + r.range(6) as u8,
    }
}

/// Genera las diez facciones del mundo (Anexo K).
pub fn facciones(rng: &mut Rng) -> Vec<Faccion> {
    (0..10).map(|i| faccion(rng, i)).collect()
}

/// Genera los seis conflictos activos: uno por eje («6×6»), entre pares de
/// facciones con escalamiento de 1 a 6.
pub fn conflictos(facciones: &[Faccion], rng: &mut Rng) -> Vec<Conflicto> {
    if facciones.len() < 2 {
        return Vec::new();
    }
    let mut salida = Vec::new();
    for (i, eje) in EJES.iter().enumerate() {
        let mut r = rng.fork(&format!("conf:{i}"));
        let n = facciones.len();
        let a = r.range(n as u32) as usize;
        let mut b = r.range(n as u32) as usize;
        if b == a {
            b = (b + 1) % n;
        }
        salida.push(Conflicto {
            eje: eje.to_string(),
            a: facciones[a].id.clone(),
            b: facciones[b].id.clone(),
            escalamiento: 1 + r.range(6) as u8,
        });
    }
    salida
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
    fn diez_facciones_y_seis_conflictos_deterministas() {
        let mut a = Rng::from_str("facc:prueba");
        let mut b = Rng::from_str("facc:prueba");
        let fa = facciones(&mut a);
        let fb = facciones(&mut b);
        assert_eq!(fa, fb);
        assert_eq!(fa.len(), 10);
        let ca = conflictos(&fa, &mut a);
        let cb = conflictos(&fb, &mut b);
        assert_eq!(ca, cb);
        assert_eq!(ca.len(), 6);
        for c in &ca {
            assert!((1..=6).contains(&c.escalamiento));
        }
    }
}
