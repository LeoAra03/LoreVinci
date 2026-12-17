//! Investigación local con caché (Anexo L, §6).
//!
//! La wiki del compilador consulta un corpus local. El motor no hace red:
//! sin corpus o sin caché fresca, el resultado es `sin_fuentes`. La caché
//! vive 30 días (`TTL_30_DIAS`); puede residir solo en memoria o también en
//! un directorio de datos que la capa de comandos cree (el compilador no
//! crea rutas del sistema por su cuenta).

use std::collections::HashMap;
use std::path::PathBuf;

use crate::topic::normalizar;

/// Vida de la caché: 30 días en segundos.
pub const TTL_30_DIAS: i64 = 30 * 24 * 60 * 60;

/// Estado de una consulta de wiki.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Estado {
    /// No hay corpus o no hay nada cacheado vigente.
    SinFuentes,
    /// Contestación servida desde la caché (con su antigüedad en segundos).
    Cacheada { edad: i64 },
}

/// Resultado de una investigación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fuentes {
    pub consulta: String,
    pub estado: Estado,
    pub entradas: Vec<String>,
}

impl Fuentes {
    pub fn sin_fuentes(consulta: &str) -> Self {
        Fuentes {
            consulta: consulta.to_string(),
            estado: Estado::SinFuentes,
            entradas: Vec::new(),
        }
    }
}

/// Caché de la wiki: memoria más directorio opcional. Nunca usa red.
pub struct Cache {
    memoria: HashMap<String, (i64, Vec<String>)>,
    directorio: Option<PathBuf>,
}

impl Cache {
    /// Caché solo en memoria.
    pub fn nueva() -> Self {
        Cache {
            memoria: HashMap::new(),
            directorio: None,
        }
    }

    /// Caché con respaldo en un directorio (la capa de comandos lo crea).
    pub fn con_directorio(ruta: impl Into<PathBuf>) -> Self {
        Cache {
            memoria: HashMap::new(),
            directorio: Some(ruta.into()),
        }
    }

    fn clave(consulta: &str) -> String {
        normalizar(consulta)
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect()
    }

    fn leer_disco(&self, clave: &str) -> Option<(i64, Vec<String>)> {
        let dir = self.directorio.as_ref()?;
        let ruta = dir.join(format!("{clave}.json"));
        let texto = std::fs::read_to_string(ruta).ok()?;
        let valor: serde_json::Value = serde_json::from_str(&texto).ok()?;
        let at = valor.get("at")?.as_i64()?;
        let entradas = valor
            .get("entradas")?
            .as_array()?
            .iter()
            .filter_map(|v| v.as_str().map(String::from))
            .collect();
        Some((at, entradas))
    }

    fn escribir_disco(&self, clave: &str, at: i64, entradas: &[String]) {
        let Some(dir) = self.directorio.as_ref() else {
            return;
        };
        if std::fs::create_dir_all(dir).is_err() {
            return;
        }
        let valor = serde_json::json!({ "at": at, "entradas": entradas });
        let ruta = dir.join(format!("{clave}.json"));
        let _ = std::fs::write(ruta, valor.to_string());
    }

    /// Guarda una respuesta en la caché (memoria y disco si existe).
    pub fn guardar(&mut self, consulta: &str, at: i64, entradas: Vec<String>) {
        let clave = Self::clave(consulta);
        self.escribir_disco(&clave, at, &entradas);
        self.memoria.insert(clave, (at, entradas));
    }

    /// Consulta la caché; `None` si no hay nada o caducó (30 días).
    pub fn vigente(&self, consulta: &str, ahora: i64) -> Option<(Estado, Vec<String>)> {
        let clave = Self::clave(consulta);
        let (at, entradas) = self
            .memoria
            .get(&clave)
            .cloned()
            .or_else(|| self.leer_disco(&clave))?;
        let edad = ahora - at;
        if edad < 0 || edad > TTL_30_DIAS {
            return None;
        }
        Some((Estado::Cacheada { edad }, entradas))
    }
}

impl Default for Cache {
    fn default() -> Self {
        Self::nueva()
    }
}

/// Consulta la wiki local: caché fresca o `sin_fuentes`. Sin red, siempre.
pub fn wiki(consulta: &str, cache: &Cache, ahora: i64) -> Fuentes {
    match cache.vigente(consulta, ahora) {
        Some((estado, entradas)) => Fuentes {
            consulta: consulta.to_string(),
            estado,
            entradas,
        },
        None => Fuentes::sin_fuentes(consulta),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sin_corpus_sin_fuentes() {
        let cache = Cache::nueva();
        let f = wiki("topico", &cache, 1_000);
        assert_eq!(f.estado, Estado::SinFuentes);
        assert!(f.entradas.is_empty());
    }

    #[test]
    fn cache_vive_treinta_dias() {
        let mut cache = Cache::nueva();
        cache.guardar("topico", 1_000, vec!["entrada".into()]);
        let f = wiki("topico", &cache, 1_000 + TTL_30_DIAS - 1);
        assert!(matches!(f.estado, Estado::Cacheada { .. }));
        assert_eq!(f.entradas, vec!["entrada".to_string()]);
        let f = wiki("topico", &cache, 1_000 + TTL_30_DIAS + 1);
        assert_eq!(f.estado, Estado::SinFuentes);
    }

    #[test]
    fn cache_en_disco_si_hay_directorio() {
        let dir = std::env::temp_dir().join(format!("lv-wiki-{}", std::process::id()));
        let mut cache = Cache::con_directorio(&dir);
        cache.guardar("isla de las cartas", 5_000, vec!["dato".into()]);
        let otra = Cache::con_directorio(&dir);
        let f = wiki("isla de las cartas", &otra, 5_100);
        assert!(matches!(f.estado, Estado::Cacheada { edad: 100 }));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
