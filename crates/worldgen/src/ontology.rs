//! Ontología del mundo (§6, Anexo K).
//!
//! Los entes que sostienen el tópico: qué existe, de qué clase y con qué
//! rasgo. Determinista: cada ente se genera con su propio `Rng` derivado.

use lv_engine::game::rng::Rng;

use crate::topic::Topico;

/// Ente ontológico del mundo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ente {
    pub id: String,
    pub nombre: String,
    pub clase: String,
    pub rasgo: String,
}

const CLASES: [&str; 6] = [
    "objeto con memoria",
    "lugar vivo",
    "costumbre con dientes",
    "oficio imposible",
    "acuerdo roto",
    "presencia discreta",
];

const RASGOS: [&str; 8] = [
    "se manifiesta al amanecer",
    "cobra un precio fijo",
    "no admite testigos",
    "se hereda sin avisar",
    "solo se percibe en grupo",
    "responde a su nombre",
    "empeora si se ignora",
    "mejora si se cuenta en voz alta",
];

/// Construye la ontología del tópico: siete entes deterministas.
pub fn construir(topico: &Topico, rng: &mut Rng) -> Vec<Ente> {
    let mut salidas = Vec::new();
    for i in 0..7 {
        let mut r = rng.fork(&format!("onto:{i}"));
        let clave = topico.claves[i % topico.claves.len()];
        let ente = Ente {
            id: format!("e{i}"),
            nombre: format!("{} de {}", CLASES[r.range(CLASES.len() as u32) as usize], clave),
            clase: CLASES[r.range(CLASES.len() as u32) as usize].to_string(),
            rasgo: RASGOS[r.range(RASGOS.len() as u32) as usize].to_string(),
        };
        salidas.push(ente);
    }
    salidas
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topic::TOPICOS;

    #[test]
    fn siete_entes_deterministas() {
        let t = &TOPICOS[0];
        let mut a = Rng::from_str("onto:prueba");
        let mut b = Rng::from_str("onto:prueba");
        assert_eq!(construir(t, &mut a), construir(t, &mut b));
    }
}
