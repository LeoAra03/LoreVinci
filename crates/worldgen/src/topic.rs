//! Tópicos jugables de MundoRol (§6, Anexo K).
//!
//! Veinte tópicos que compilan a un mundo jugable sin red. Cada tópico se
//! normaliza, se investiga contra el corpus local (que puede no existir:
//! `sin_fuentes`) y se compila con el `Rng` de la semilla. La
//! normalización sigue el contrato de plegado: minúsculas y sin marcas
//! diacríticas combinantes (U+0300–U+036F).

/// Tópico jugable: la entrada del compilador de mundos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Topico {
    pub id: &'static str,
    pub titulo: &'static str,
    pub premisa: &'static str,
    pub genero: &'static str,
    pub paleta: [&'static str; 3],
    pub claves: &'static [&'static str],
}

/// Resultado determinista de la clasificación de una frase libre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clasificacion {
    pub genero: String,
    pub epoca: String,
    pub dominios: Vec<String>,
    pub plantilla: &'static Topico,
}

/// Los 20 tópicos jugables de MundoRol (sin red).
pub const TOPICOS: [Topico; 20] = [
    Topico {
        id: "mercado-recuerdos",
        titulo: "El Mercado de los Recuerdos Prestados",
        premisa: "un mercado donde los recuerdos se compran, se venden y se devuelven averiados",
        genero: "cotidiano-fantastico",
        paleta: ["#2b1d16", "#c98a4b", "#f2e4c9"],
        claves: &["mercado", "recuerdos", "prestamos", "trueque"],
    },
    Topico {
        id: "ciudad-martes",
        titulo: "La Ciudad Que Se Hunde Los Martes",
        premisa: "una ciudad que se hunde cada martes y amanece arrastrada a otro sitio",
        genero: "surreal",
        paleta: ["#101c26", "#3f7d8c", "#e0b25c"],
        claves: &["ciudad", "marea", "martes", "ruinas"],
    },
    Topico {
        id: "isla-cartas",
        titulo: "La Isla de las Cartas Sin Destinatario",
        premisa: "una isla donde acaban las cartas que nunca llegaron a quien iban",
        genero: "maritimo",
        paleta: ["#0e2230", "#2e7f8c", "#e8d8b0"],
        claves: &["isla", "cartas", "correo", "naufragios"],
    },
    Topico {
        id: "teatro-sombras",
        titulo: "El Teatro de las Sombras Alquiladas",
        premisa: "un teatro que alquila sombras para representar la vida de sus dueños",
        genero: "intriga",
        paleta: ["#1a1020", "#6d4b8f", "#e6c675"],
        claves: &["teatro", "sombras", "alquiler", "escena"],
    },
    Topico {
        id: "jardin-invierno",
        titulo: "El Jardín Donde Nunca Llega el Invierno",
        premisa: "un jardín eterno donde lo que se planta olvida morir",
        genero: "fantastico",
        paleta: ["#12241a", "#3e7d4f", "#e9dfb8"],
        claves: &["jardin", "estaciones", "plantas", "eternidad"],
    },
    Topico {
        id: "tren-estaciones",
        titulo: "El Tren de las Estaciones Perdidas",
        premisa: "un tren que solo para en estaciones que el mundo ya olvidó",
        genero: "viajes",
        paleta: ["#161a24", "#4a5d8a", "#d9a441"],
        claves: &["tren", "estaciones", "viaje", "horarios"],
    },
    Topico {
        id: "relojeria-horas",
        titulo: "La Relojería de las Horas Fallidas",
        premisa: "una relojería que repara las horas que a alguien le salieron mal",
        genero: "cotidiano",
        paleta: ["#221b12", "#8a6a33", "#e8cf9a"],
        claves: &["relojeria", "horas", "tiempo", "reparacion"],
    },
    Topico {
        id: "puente-nombres",
        titulo: "El Puente de los Nombres Olvidados",
        premisa: "un puente que solo se cruza dejando el nombre en el peaje",
        genero: "surreal",
        paleta: ["#141c1f", "#4d7d72", "#dcc99a"],
        claves: &["puente", "nombres", "peaje", "olvido"],
    },
    Topico {
        id: "mina-ecos",
        titulo: "La Mina de los Ecos Que Responden",
        premisa: "una mina donde los ecos contestan preguntas que aún no se han hecho",
        genero: "oscuro",
        paleta: ["#0f1216", "#3c4a5a", "#b98d4f"],
        claves: &["mina", "ecos", "profundidad", "respuestas"],
    },
    Topico {
        id: "casa-voces",
        titulo: "La Casa de las Voces Emparedadas",
        premisa: "una casa cuyas paredes guardan las conversaciones que alguien quiso olvidar",
        genero: "terror-sereno",
        paleta: ["#1b1416", "#6e3b44", "#d9b9a4"],
        claves: &["casa", "voces", "paredes", "secretos"],
    },
    Topico {
        id: "farol-mentiroso",
        titulo: "El Farol del Norte Que Miente",
        premisa: "un farol que alumbra caminos que no llevan a ningún sitio",
        genero: "maritimo",
        paleta: ["#0d1a22", "#2f6b7a", "#e2a75e"],
        claves: &["farol", "norte", "caminos", "bruma"],
    },
    Topico {
        id: "gremio-silencios",
        titulo: "El Gremio de los Silencios Comerciables",
        premisa: "un gremio que compra silencios y los revende a mejor precio",
        genero: "intriga",
        paleta: ["#171522", "#54467d", "#dbc986"],
        claves: &["gremio", "silencios", "comercio", "contratos"],
    },
    Topico {
        id: "parque-caidas",
        titulo: "El Parque de las Caídas sin Golpe",
        premisa: "un parque donde se puede caer sin hacerse daño, pero no sin consecuencias",
        genero: "surreal",
        paleta: ["#132018", "#4b8a5e", "#e5d3a1"],
        claves: &["parque", "caidas", "gravedad", "juegos"],
    },
    Topico {
        id: "archivo-lluvias",
        titulo: "El Archivo de las Lluvias Ajenas",
        premisa: "un archivo donde se catalogan las lluvias que cayeron en otras vidas",
        genero: "melancolico",
        paleta: ["#141c26", "#3f5f8a", "#c9c2a8"],
        claves: &["archivo", "lluvias", "catalogo", "memoria"],
    },
    Topico {
        id: "taberna-derrotas",
        titulo: "La Taberna de las Derrotas Celebradas",
        premisa: "una taberna donde cada derrota se sirve con su correspondiente brindis",
        genero: "cotidiano",
        paleta: ["#201410", "#8a4b2d", "#e9c07a"],
        claves: &["taberna", "derrotas", "brindis", "camareros"],
    },
    Topico {
        id: "invernadero-extintos",
        titulo: "El Invernadero de los Animales Extintos",
        premisa: "un invernadero donde florecen las especies que el mundo dejó atrás",
        genero: "fantastico",
        paleta: ["#101f18", "#3d7d5a", "#e2d9a8"],
        claves: &["invernadero", "extincion", "especies", "botanica"],
    },
    Topico {
        id: "observatorio-promesas",
        titulo: "El Observatorio de las Promesas Incumplidas",
        premisa: "un observatorio donde cada promesa rota es una constelación",
        genero: "cosmico",
        paleta: ["#0c1020", "#3b3f7d", "#d9c17a"],
        claves: &["observatorio", "promesas", "estrellas", "mapas"],
    },
    Topico {
        id: "escuela-navegantes",
        titulo: "La Escuela de los Navegantes sin Mar",
        premisa: "una escuela que enseña a navegar donde no hay mar que surcar",
        genero: "viajes",
        paleta: ["#13212b", "#3f7089", "#e0c184"],
        claves: &["escuela", "navegantes", "cartas nauticas", "rumbo"],
    },
    Topico {
        id: "hospital-diferidas",
        titulo: "El Hospital de las Elecciones Diferidas",
        premisa: "un hospital donde se recuperan las decisiones que alguien aplazó demasiado",
        genero: "oscuro",
        paleta: ["#151a1e", "#47707a", "#d4c2a0"],
        claves: &["hospital", "decisiones", "recuperacion", "salas"],
    },
    Topico {
        id: "imprenta-finales",
        titulo: "La Imprenta de los Finales Felices",
        premisa: "una imprenta que estampa finales felices que nunca les pasan a sus dueños",
        genero: "surreal",
        paleta: ["#1d1620", "#6d4a7d", "#e5c98a"],
        claves: &["imprenta", "finales", "tinta", "historias"],
    },
];

/// Normalización de tópico (contrato de plegado): minúsculas y sin marcas
/// diacríticas combinantes (U+0300–U+036F).
pub fn normalizar(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => Some('a'),
            'é' | 'è' | 'ë' | 'ê' => Some('e'),
            'í' | 'ì' | 'ï' | 'î' => Some('i'),
            'ó' | 'ò' | 'ö' | 'ô' => Some('o'),
            'ú' | 'ù' | 'ü' | 'û' => Some('u'),
            'ñ' => Some('n'),
            c if ('\u{0300}'..='\u{036f}').contains(&c) => None,
            c => Some(c),
        })
        .collect()
}

/// Busca un tópico por id (comparación normalizada).
pub fn buscar(id: &str) -> Option<&'static Topico> {
    let nid = normalizar(id);
    TOPICOS.iter().find(|t| normalizar(t.id) == nid)
}

/// Clasifica tópico libre mediante léxico local y elige plantilla por solapamiento.
pub fn clasificar(entrada: &str) -> Clasificacion {
    let q = normalizar(entrada);
    let palabras: Vec<&str> = q
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() > 2)
        .collect();
    let indice = TOPICOS
        .iter()
        .enumerate()
        .max_by_key(|(_, t)| {
            t.claves
                .iter()
                .map(|k| {
                    let k = normalizar(k);
                    palabras
                        .iter()
                        .filter(|w| (k.contains(**w) || k.as_str() == **w))
                        .count()
                })
                .sum::<usize>()
        })
        .map(|(i, _)| i)
        .unwrap_or(0);
    let plantilla = buscar(TOPICOS[indice].id).unwrap_or(&TOPICOS[0]);
    let genero = if contiene_alguna(&q, &["terror", "horror", "pesadilla"]) {
        "terror"
    } else if contiene_alguna(&q, &["ciencia ficcion", "espacial", "robot", "futuro"]) {
        "ciencia-ficcion"
    } else if contiene_alguna(&q, &["fantasia", "magia", "dragon", "hechizo"]) {
        "fantasia"
    } else if contiene_alguna(&q, &["misterio", "detective", "crimen", "intriga"]) {
        "misterio"
    } else if contiene_alguna(&q, &["romance", "amor", "cortejo"]) {
        "romance"
    } else {
        plantilla.genero
    };
    let epoca = if contiene_alguna(&q, &["medieval", "feudal", "castillo"]) {
        "medieval"
    } else if contiene_alguna(&q, &["antiguo", "romano", "clasico"]) {
        "antigua"
    } else if contiene_alguna(&q, &["victoriano", "industrial", "siglo xix"]) {
        "industrial"
    } else if contiene_alguna(&q, &["futuro", "espacial", "galaxia"]) {
        "futura"
    } else {
        "indeterminada"
    };
    let dominios: Vec<String> = [
        "agua", "fuego", "rayo", "tierra", "aire", "sombra", "luz", "metal", "vida", "muerte",
        "mente", "tiempo",
    ]
    .iter()
    .filter(|d| q.contains(**d))
    .map(|d| (*d).to_string())
    .collect();
    Clasificacion {
        genero: genero.to_string(),
        epoca: epoca.to_string(),
        dominios,
        plantilla,
    }
}

fn contiene_alguna(texto: &str, terminos: &[&str]) -> bool {
    terminos.iter().any(|t| texto.contains(t))
}

/// Lista los tópicos en JSON plano (para la capa de comandos).
pub fn listar() -> Vec<serde_json::Value> {
    TOPICOS
        .iter()
        .map(|t| {
            serde_json::json!({
                "id": t.id, "titulo": t.titulo, "premisa": t.premisa,
                "genero": t.genero, "paleta": t.paleta, "claves": t.claves,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn veinte_topicos_jugables() {
        assert_eq!(TOPICOS.len(), 20);
        for t in TOPICOS {
            assert!(!t.id.is_empty() && !t.titulo.is_empty() && !t.premisa.is_empty());
            assert!(buscar(t.id).is_some());
        }
    }

    #[test]
    fn normalizacion_del_contrato() {
        // El plegado quita las marcas combinantes (U+0300–U+036F).
        assert_eq!(
            normalizar("  To\u{301}pico A\u{301}CRIDO "),
            "topico acrido"
        );
    }
}
