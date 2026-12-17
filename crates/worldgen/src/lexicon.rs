//! Léxico del compilador de mundos (Anexo K).
//!
//! Doce familias fonológicas deterministas generan nombres de personajes y
//! topónimos. Los topónimos terminan en uno de los sufijos del contrato:
//! `-holm`, `-dar`, `-kesh`, `-vora`, `-lin`. Todo el azar entra por el
//! `Rng` inyectado: misma semilla, mismos nombres.

use lv_engine::game::rng::Rng;

/// Sufijos de topónimo del contrato (Anexo K).
pub const SUFIJOS_TOPONIMO: [&str; 5] = ["-holm", "-darwin", "-kesh", "-vora", "-lin"];

/// Familia fonológica: ritmos silábicos y material fonético.
pub struct Familia {
    pub id: &'static str,
    pub nombre: &'static str,
    pub inicios: &'static [&'static str],
    pub nucleos: &'static [&'static str],
    pub fines: &'static [&'static str],
    pub sufijos: &'static [&'static str],
}

/// Las 12 familias fonológicas (Anexo K).
pub const FAMILIAS: [Familia; 12] = [
    Familia {
        id: "nordica",
        nombre: "nórdica",
        inicios: &["sk", "br", "thor", "ha", "ulf", "rin", "geir", "val"],
        nucleos: &["a", "e", "i", "o", "au", "ei"],
        fines: &["d", "r", "n", "g", "l", "m"],
        sufijos: &["-holm"],
    },
    Familia {
        id: "eslava",
        nombre: "eslava",
        inicios: &["mir", "dob", "yaro", "slav", "gor", "mil", "rad", "vit"],
        nucleos: &["a", "e", "i", "o", "ya", "yu"],
        fines: &["slav", "mir", "na", "ko", "vic", "dan"],
        sufijos: &["-darwin"],
    },
    Familia {
        id: "semitica",
        nombre: "semítica",
        inicios: &["al", "zar", "neh", "kal", "rib", "sam", "tah", "umm"],
        nucleos: &["a", "i", "u", "ai", "e"],
        fines: &["ir", "im", "ar", "un", "esh", "am"],
        sufijos: &["-kesh"],
    },
    Familia {
        id: "iberica",
        nombre: "ibérica",
        inicios: &["guad", "al", "mir", "val", "tor", "sol", "nav", "jar"],
        nucleos: &["a", "e", "i", "o", "ue", "ia"],
        fines: &["n", "z", "l", "r", "s", "x"],
        sufijos: &["-vora"],
    },
    Familia {
        id: "baltica",
        nombre: "báltica",
        inicios: &["lin", "gau", "kel", "mel", "au", "pau", "jū", "sal"],
        nucleos: &["a", "e", "i", "u", "ai", "au"],
        fines: &["s", "n", "l", "t", "k", "v"],
        sufijos: &["-lin"],
    },
    Familia {
        id: "celtica",
        nombre: "céltica",
        inicios: &["bren", "caer", "dun", "kil", "llan", "mor", "ard", "inn"],
        nucleos: &["a", "e", "i", "o", "ae", "ui"],
        fines: &["th", "gh", "n", "r", "w", "s"],
        sufijos: &["-holm", "-kesh"],
    },
    Familia {
        id: "griega",
        nombre: "griega",
        inicios: &["tha", "neo", "kal", "pel", "arg", "hel", "lyk", "xen"],
        nucleos: &["a", "e", "i", "o", "ou", "ai"],
        fines: &["s", "on", "os", "is", "ra", "me"],
        sufijos: &["-lin", "-vora"],
    },
    Familia {
        id: "nahuatl",
        nombre: "náhuatl",
        inicios: &["xoch", "teotl", "azc", "mex", "cuauh", "tlan", "itz", "olol"],
        nucleos: &["a", "e", "i", "o", "tl", "au"],
        fines: &["tl", "co", "c", "n", "x", "qui"],
        sufijos: &["-vora", "-kesh"],
    },
    Familia {
        id: "nordica-sur",
        nombre: "nórdica del sur",
        inicios: &["fen", "hel", "yst", "rav", "sol", "drau", "varg", "skad"],
        nucleos: &["a", "e", "i", "o", "y", "au"],
        fines: &["nd", "ld", "rg", "st", "rn", "sk"],
        sufijos: &["-holm", "-darwin"],
    },
    Familia {
        id: "arabe",
        nombre: "arábiga",
        inicios: &["bahr", "ram", "say", "had", "nur", "zaf", "qas", "wan"],
        nucleos: &["a", "i", "u", "aa", "ee"],
        fines: &["ir", "an", "ul", "ar", "in", "ab"],
        sufijos: &["-kesh", "-darwin"],
    },
    Familia {
        id: "urálica",
        nombre: "urálica",
        inicios: &["kaj", "suo", "jär", "umi", "tal", "vel", "häm", "raj"],
        nucleos: &["a", "e", "i", "o", "u", "y"],
        fines: &["nen", "la", "ri", "sa", "ma", "ko"],
        sufijos: &["-lin", "-holm"],
    },
    Familia {
        id: "andaluza",
        nombre: "del sur",
        inicios: &["al", "ben", "cal", "jal", "lu", "mor", "veg", "zah"],
        nucleos: &["a", "e", "i", "o", "ue", "ai"],
        fines: &["z", "l", "j", "n", "r", "x"],
        sufijos: &["-vora", "-lin"],
    },
];

/// Escoge una familia con el `Rng` inyectado.
pub fn familia(rng: &mut Rng) -> &'static Familia {
    &FAMILIAS[rng.range(FAMILIAS.len() as u32) as usize]
}

fn silaba(rng: &mut Rng, f: &Familia) -> String {
    format!(
        "{}{}{}",
        f.inicios[rng.range(f.inicios.len() as u32) as usize],
        f.nucleos[rng.range(f.nucleos.len() as u32) as usize],
        f.fines[rng.range(f.fines.len() as u32) as usize]
    )
}

/// Nombre propio determinista de dos o tres sílabas.
pub fn nombre(rng: &mut Rng, f: &Familia) -> String {
    let n = 2 + rng.range(2);
    let mut s = String::new();
    for i in 0..n {
        let sil = silaba(rng, f);
        if i == 0 {
            let mut cs = sil.chars();
            if let Some(c) = cs.next() {
                s.push(c.to_ascii_uppercase());
                s.push_str(cs.as_str());
            }
        } else {
            s.push_str(&sil);
        }
    }
    s
}

/// Topónimo determinista: nombre de la familia más sufijo del contrato
/// (`-holm`, `-darwin`, `-kesh`, `-vora`, `-lin`).
pub fn toponimo(rng: &mut Rng, f: &Familia) -> String {
    let base = nombre(rng, f).to_lowercase();
    let suf = f.sufijos[rng.range(f.sufijos.len() as u32) as usize];
    format!("{base}{suf}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doce_familias_y_sufijos_del_contrato() {
        assert_eq!(FAMILIAS.len(), 12);
        for s in SUFIJOS_TOPONIMO {
            assert!(FAMILIAS.iter().any(|f| f
                .sufijos
                .iter()
                .any(|x| x.trim_start_matches('-') == s.trim_start_matches('-'))));
        }
    }

    #[test]
    fn determinismo_de_nombres() {
        let mut a = Rng::from_str("lex:prueba");
        let mut b = Rng::from_str("lex:prueba");
        for _ in 0..20 {
            let fa = familia(&mut a);
            let fb = familia(&mut b);
            assert_eq!(nombre(&mut a, fa), nombre(&mut b, fb));
            assert_eq!(toponimo(&mut a, fa), toponimo(&mut b, fb));
        }
    }
}
