//! Geografía del mundo y su mapa SVG determinista (§6, Anexo K).
//!
//! Los lugares llevan topónimos del léxico y coordenadas derivadas del
//! `Rng`. El mapa es un SVG estático (sin scripts): misma semilla, mismos
//! píxeles de vector.

use lv_engine::game::rng::Rng;

use crate::lexicon;
use crate::topic::Topico;

/// Lugar del mundo con posición en el mapa (0..100 en ambos ejes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lugar {
    pub id: String,
    pub nombre: String,
    pub tipo: String,
    pub x: u32,
    pub y: u32,
}

const TIPOS_LUGAR: [&str; 6] = [
    "plaza",
    "frontera",
    "mercado",
    "ruina",
    "puerto interior",
    "camino viejo",
];

/// Genera un lugar con topónimo del léxico y posición dispersa.
pub fn lugar(topico: &Topico, rng: &mut Rng, i: usize) -> Lugar {
    let mut r = rng.fork(&format!("geo:{i}"));
    let fam = lexicon::familia(&mut r);
    let tipo = TIPOS_LUGAR[r.range(TIPOS_LUGAR.len() as u32) as usize];
    let nombre = if i == 0 {
        // El lugar principal se ancla al concepto nuclear del tópico.
        format!("{} de la {}", lexicon::toponimo(&mut r, fam), topico.claves[0])
    } else {
        lexicon::toponimo(&mut r, fam)
    };
    Lugar {
        id: format!("l{i}"),
        nombre,
        tipo: tipo.to_string(),
        // Rejilla dispersa: cada lugar cae en su celda de una malla 5x3
        // para que los puntos no se pisen en el mapa.
        x: (i as u32 % 5) * 20 + 6 + r.range(8),
        y: (i as u32 / 5) * 34 + 12 + r.range(16),
    }
}

/// Genera los cinco lugares del mundo.
pub fn lugares(topico: &Topico, rng: &mut Rng) -> Vec<Lugar> {
    (0..5).map(|i| lugar(topico, rng, i)).collect()
}

/// Mapa SVG determinista de los lugares (640x360, sin scripts).
pub fn mapa_svg(lugares: &[Lugar], titulo: &str) -> String {
    let mut s = String::new();
    s.push_str(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360" width="640" height="360" role="img">"##);
    s.push_str(&format!("<title>{}</title>", crate::escape(titulo)));
    s.push_str(r##"<rect width="640" height="360" fill="#101820"/>"##);
    for l in lugares {
        let cx = 32.0 + (l.x as f64 / 100.0) * 576.0;
        let cy = 32.0 + (l.y as f64 / 100.0) * 296.0;
        s.push_str(&format!(
            r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="7" fill="#e0b25c" stroke="#101820" stroke-width="2"/>"##
        ));
        s.push_str(&format!(
            r##"<text x="{:.1}" y="{:.1}" fill="#e8e2d4" font-size="13" font-family="serif">{}</text>"##,
            cx + 10.0,
            cy + 4.0,
            crate::escape(&l.nombre)
        ));
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topic::TOPICOS;

    #[test]
    fn mapa_determinista_y_sin_scripts() {
        let t = &TOPICOS[1];
        let mut a = Rng::from_str("geo:prueba");
        let l1 = lugares(t, &mut a);
        let svg = mapa_svg(&l1, "Mapa");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
        assert!(!svg.contains("script"));
        let mut b = Rng::from_str("geo:prueba");
        assert_eq!(svg, mapa_svg(&lugares(t, &mut b), "Mapa"));
    }
}
