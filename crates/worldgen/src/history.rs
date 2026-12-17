//! Historia del mundo (§6, Anexo K).
//!
//! Una línea de tiempo de hitos deterministas: qué pasó antes de que la
//! partida empiece. Los hitos entran en el canon y en los eventos del
//! mundo al sellar.

use lv_engine::game::rng::Rng;

use crate::topic::Topico;

/// Hito histórico del mundo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hito {
    pub id: String,
    pub era: u8,
    pub texto: String,
    pub impacto: u8,
}

const VERBOS: [&str; 6] = [
    "fundó",
    "cerró",
    "perdió",
    "redescubrió",
    "alquiló",
    "declaró imposible",
];

const CIERRES: [&str; 6] = [
    "y nadie lo celebró",
    "y todo siguió igual",
    "con un testigo de más",
    "antes de tiempo",
    "y el precio quedó pendiente",
    "sin dejar acta",
];

/// Genera un hito de la historia del mundo.
pub fn hito(topico: &Topico, rng: &mut Rng, i: usize) -> Hito {
    let mut r = rng.fork(&format!("hist:{i}"));
    let clave = topico.claves[i % topico.claves.len()];
    let fam = crate::lexicon::familia(&mut r);
    let texto = format!(
        "La {} {} {} {}",
        clave,
        VERBOS[r.range(VERBOS.len() as u32) as usize],
        crate::lexicon::toponimo(&mut r, fam),
        CIERRES[r.range(CIERRES.len() as u32) as usize]
    );
    Hito {
        id: format!("h{i}"),
        era: (i % 3) as u8,
        texto,
        impacto: 1 + r.range(3) as u8,
    }
}

/// Genera los seis hitos de historia en tres eras.
pub fn relato(topico: &Topico, rng: &mut Rng) -> Vec<Hito> {
    (0..6).map(|i| hito(topico, rng, i)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topic::TOPICOS;

    #[test]
    fn relato_determinista_de_seis_hitos() {
        let t = &TOPICOS[2];
        let mut a = Rng::from_str("hist:prueba");
        let mut b = Rng::from_str("hist:prueba");
        let r1 = relato(t, &mut a);
        assert_eq!(r1.len(), 6);
        assert_eq!(r1, relato(t, &mut b));
    }
}
