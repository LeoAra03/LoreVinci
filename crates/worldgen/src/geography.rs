//! Geografía determinista del mundo: lugares, relieve, biomas, ríos y SVG.
//!
//! Los ríos nacen en las cotas altas y sus trazados terminan en el mar. La
//! cartografía no usa canvas ni fuentes de azar externas.

use lv_engine::game::rng::Rng;

use crate::lexicon;
use crate::topic::Topico;

/// Lugar geográfico del mundo (coordenadas normalizadas 0..100).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lugar {
    pub id: String,
    pub nombre: String,
    pub tipo: String,
    pub bioma: String,
    pub recurso: String,
    pub elevacion: u8,
    pub x: u32,
    pub y: u32,
}

/// Curso fluvial con nacimiento y desembocadura verificables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rio {
    pub id: String,
    pub nombre: String,
    pub origen_id: String,
    pub destino_mar: bool,
    pub puntos: Vec<(u32, u32)>,
}

const TIPOS_LUGAR: [&str; 8] = [
    "capital",
    "frontera",
    "mercado",
    "ruina",
    "puerto",
    "aldea",
    "paso de montaña",
    "santuario",
];
const BIOMAS: [&str; 8] = [
    "bosque templado",
    "costa brumosa",
    "llanura fértil",
    "marisma",
    "estepa ventosa",
    "bosque de coníferas",
    "valle volcánico",
    "altiplano frío",
];
const RECURSOS: [&str; 8] = [
    "madera resinosa",
    "sal de veta",
    "hierro oscuro",
    "grano tardío",
    "vidrio volcánico",
    "tintes de raíz",
    "piedra azul",
    "pescado ahumado",
];

/// Genera un lugar del mapa, con características de terreno y recurso.
pub fn lugar(topico: &Topico, rng: &mut Rng, i: usize) -> Lugar {
    let mut r = rng.fork(&format!("geo:{i}"));
    let fam = lexicon::familia(&mut r);
    let tipo = TIPOS_LUGAR[r.range(TIPOS_LUGAR.len() as u32) as usize];
    let nombre = if i == 0 {
        format!(
            "{} de la {}",
            lexicon::toponimo(&mut r, fam),
            topico.claves[0]
        )
    } else {
        lexicon::toponimo(&mut r, fam)
    };
    let x = ((i as u32) % 4) * 24 + 8 + r.range(12);
    let y = ((i as u32) / 4) * 28 + 8 + r.range(12);
    let elevacion = ((100u32).saturating_sub(y) + r.range(25)) as u8;
    Lugar {
        id: format!("l{i}"),
        nombre,
        tipo: tipo.to_string(),
        bioma: BIOMAS[r.range(BIOMAS.len() as u32) as usize].to_string(),
        recurso: RECURSOS[r.range(RECURSOS.len() as u32) as usize].to_string(),
        elevacion,
        x,
        y,
    }
}

/// Genera ocho asentamientos y elimina colisiones sin depender del hash-map.
pub fn lugares(topico: &Topico, rng: &mut Rng) -> Vec<Lugar> {
    let mut salida: Vec<Lugar> = (0..8).map(|i| lugar(topico, rng, i)).collect();
    let mut usados = std::collections::HashSet::new();
    for lugar in &mut salida {
        if !usados.insert(lugar.nombre.to_lowercase()) {
            lugar.nombre = format!("{}-{}", lugar.nombre, lugar.id);
            usados.insert(lugar.nombre.to_lowercase());
        }
    }
    salida
}

/// Traza dos ríos desde las cotas más altas hasta la costa sur (y=100).
pub fn rios(lugares: &[Lugar]) -> Vec<Rio> {
    let mut altos: Vec<&Lugar> = lugares.iter().collect();
    altos.sort_by(|a, b| b.elevacion.cmp(&a.elevacion).then_with(|| a.id.cmp(&b.id)));
    altos
        .into_iter()
        .take(2)
        .enumerate()
        .map(|(i, fuente)| {
            let y_mid = (fuente.y + 100) / 2;
            Rio {
                id: format!("r{i}"),
                nombre: format!("Río {}", fuente.nombre),
                origen_id: fuente.id.clone(),
                destino_mar: true,
                puntos: vec![
                    (fuente.x, fuente.y),
                    (source_shift(fuente.x, i), y_mid),
                    (source_shift(fuente.x, i + 1), 100),
                ],
            }
        })
        .collect()
}

fn source_shift(x: u32, i: usize) -> u32 {
    (x + (i as u32) * 9 + 7).min(100)
}

/// SVG estático del mapa, con hidrografía, etiquetas y relieve esquemático.
pub fn mapa_svg(lugares: &[Lugar], titulo: &str) -> String {
    mapa_svg_con_rios(lugares, &rios(lugares), titulo)
}

/// Variante que permite congelar explícitamente los ríos en el compilado.
pub fn mapa_svg_con_rios(lugares: &[Lugar], rios: &[Rio], titulo: &str) -> String {
    let mut s = String::new();
    s.push_str(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360" width="640" height="360" role="img">"##
    );
    s.push_str(&format!("<title>{}</title>", crate::escape(titulo)));
    s.push_str(
        r##"<rect width="640" height="360" fill="#101820"/><path d="M0 326 Q160 302 320 330 T640 318 L640 360 L0 360Z" fill="#183b50"/>"##
    );
    for river in rios {
        let points = river
            .puntos
            .iter()
            .map(|(x, y)| {
                format!(
                    "{:.1},{:.1}",
                    32.0 + (*x as f64) * 5.76,
                    32.0 + (*y as f64) * 2.96
                )
            })
            .collect::<Vec<_>>()
            .join(" ");
        s.push_str(
            &format!(
                r##"<polyline points="{points}" fill="none" stroke="#64b9d4" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>"##
            )
        );
    }
    for l in lugares {
        let cx = 32.0 + ((l.x as f64) / 100.0) * 576.0;
        let cy = 32.0 + ((l.y as f64) / 100.0) * 296.0;
        s.push_str(
            &format!(
                r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="7" fill="#e0b25c" stroke="#101820" stroke-width="2"/>"##
            )
        );
        s.push_str(
            &format!(
                r##"<text x="{:.1}" y="{:.1}" fill="#e8e2d4" font-size="13" font-family="serif">{}</text>"##,
                cx + 10.0,
                cy + 4.0,
                crate::escape(&l.nombre)
            )
        );
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topic::TOPICOS;

    #[test]
    fn mapa_determinista_con_rio_desde_altura_hasta_mar() {
        let t = &TOPICOS[1];
        let mut a = Rng::from_str("geo:prueba");
        let l1 = lugares(t, &mut a);
        let rios = rios(&l1);
        assert_eq!(l1.len(), 8);
        assert_eq!(rios.len(), 2);
        assert!(rios
            .iter()
            .all(|r| r.destino_mar && r.puntos.last().is_some_and(|p| p.1 == 100)));
        let origen = l1.iter().find(|l| l.id == rios[0].origen_id).unwrap();
        assert!(l1.iter().all(|l| l.elevacion <= origen.elevacion));
        let svg = mapa_svg_con_rios(&l1, &rios, "Mapa <seguro>");
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
        assert!(
            !svg.contains("script") && svg.contains("&lt;seguro&gt;") && svg.contains("polyline")
        );
        let mut b = Rng::from_str("geo:prueba");
        let l2 = lugares(t, &mut b);
        assert_eq!(svg, mapa_svg(&l2, "Mapa <seguro>"));
    }
}
