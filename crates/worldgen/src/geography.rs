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
        r##"<rect width="640" height="360" fill="#1b1022"/><path d="M0 326 Q160 302 320 330 T640 318 L640 360 L0 360Z" fill="#251733"/><path d="M38 250 C48 171 85 107 158 79 C218 56 252 79 300 63 C365 41 419 72 456 92 C510 91 567 131 594 185 C617 232 587 273 548 292 C481 317 419 292 364 307 C299 325 252 298 196 309 C127 318 77 291 38 250Z" fill="#2f1e40" stroke="#6a4b82" stroke-width="2"/><g fill="none" stroke="#5b426f" stroke-width="1.25" opacity=".82"><path d="M67 239 C78 177 107 125 169 101 C225 80 255 100 302 84 C360 65 410 90 440 108 C490 110 547 145 565 190 C581 230 556 254 525 271 C468 291 415 269 359 283 C300 299 252 277 199 289 C145 296 99 276 67 239Z"/><path d="M100 230 C108 182 132 144 181 123 C226 105 261 123 305 106 C352 89 397 108 424 127 C466 130 518 158 535 195 C548 226 529 242 501 254 C455 270 410 251 356 265 C307 278 259 258 209 271 C162 278 126 263 100 230Z"/><path d="M137 220 C144 185 162 159 195 143 C230 128 264 143 305 128 C343 115 380 129 404 146 C440 149 484 169 500 199 C510 223 495 233 473 242 C438 252 404 238 357 249 C315 259 269 242 220 254 C181 261 153 249 137 220Z"/><path d="M177 214 C183 190 196 172 215 159 C242 148 270 160 304 148 C335 139 364 151 386 165 C415 168 450 183 463 204 C470 220 457 226 440 231 C410 238 393 225 357 236 C319 244 278 227 233 239 C204 243 187 235 177 214Z"/></g>"##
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
                r##"<polyline points="{points}" fill="none" stroke="#cbb9dc" stroke-opacity=".92" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/>"##
            )
        );
    }
    for l in lugares {
        let cx = 32.0 + ((l.x as f64) / 100.0) * 576.0;
        let cy = 32.0 + ((l.y as f64) / 100.0) * 296.0;
        s.push_str(
            &format!(
                r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="6" fill="#f0b429" stroke="#1b1022" stroke-width="2"/>"##
            )
        );
        s.push_str(
            &format!(
                r##"<text x="{:.1}" y="{:.1}" fill="#f4ecf9" font-size="12" font-family="serif">{}</text>"##,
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
        assert!(svg.contains("#1b1022") && svg.contains("#2f1e40") && svg.contains("#f0b429"));
        assert!(svg.contains(r#"stroke="#5b426f""#));
        assert!(!svg.contains("#64b9d4"));
        let mut b = Rng::from_str("geo:prueba");
        let l2 = lugares(t, &mut b);
        assert_eq!(svg, mapa_svg(&l2, "Mapa <seguro>"));
    }
}
