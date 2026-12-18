//! Historia causal del mundo (Anexo K): seis hitos entre los años 200 y 800.
//! Los dos primeros dejan agravios todavía activos y con plazo visible.

use crate::topic::Topico;
use lv_engine::game::rng::Rng;

/// Hito histórico con año de calendario y, si corresponde, agravio activo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hito {
    pub id: String,
    pub era: u8,
    pub anio: u16,
    pub texto: String,
    pub impacto: u8,
    pub agravio_activo: bool,
    pub plazo_turnos: Option<u16>,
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
    "y el pacto quedó pendiente",
    "con un testigo de más",
    "antes de tiempo",
    "y el precio quedó sin pagar",
    "sin dejar acta",
];

/// Genera un hito causal, relacionado con los recursos y fronteras del tópico.
pub fn hito(topico: &Topico, rng: &mut Rng, i: usize) -> Hito {
    let mut r = rng.fork(&format!("hist:{i}"));
    let clave = topico.claves[i % topico.claves.len()];
    let fam = crate::lexicon::familia(&mut r);
    let texto = format!(
        "La {} {} {} {}, tras una disputa por {}",
        clave,
        VERBOS[r.range(VERBOS.len() as u32) as usize],
        crate::lexicon::toponimo(&mut r, fam),
        CIERRES[r.range(CIERRES.len() as u32) as usize],
        topico.claves[(i + 1) % topico.claves.len()]
    );
    Hito {
        id: format!("h{i}"),
        era: (i % 3) as u8,
        anio: 200 + (i as u16) * 100 + (r.range(50) as u16),
        texto,
        impacto: 1 + (r.range(3) as u8),
        agravio_activo: i < 2,
        plazo_turnos: if i < 2 {
            Some(12 + (r.range(20) as u16))
        } else {
            None
        },
    }
}

/// Seis hitos mayores entre los años 200 y 800, en orden cronológico.
pub fn relato(topico: &Topico, rng: &mut Rng) -> Vec<Hito> {
    let mut hitos: Vec<Hito> = (0..6).map(|i| hito(topico, rng, i)).collect();
    hitos.sort_by_key(|h| h.anio);
    hitos
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topic::TOPICOS;

    #[test]
    fn historia_determinista_con_agravios_activos_y_plazo() {
        let t = &TOPICOS[2];
        let mut a = Rng::from_str("hist:prueba");
        let mut b = Rng::from_str("hist:prueba");
        let r1 = relato(t, &mut a);
        assert_eq!(r1.len(), 6);
        assert_eq!(r1, relato(t, &mut b));
        assert!(r1.iter().all(|h| (200..=800).contains(&h.anio)));
        assert!(r1.windows(2).all(|w| w[0].anio <= w[1].anio));
        assert!(
            r1.iter()
                .filter(|h| h.agravio_activo && h.plazo_turnos.is_some())
                .count()
                >= 2
        );
    }
}
