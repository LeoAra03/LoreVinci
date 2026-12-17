//! Compilador de mundos de LoreVinci (MundoRol).
//!
//! Convierte un tópico en un mundo completo y sellado: normalización,
//! investigación desde corpus local (con caché opcional de 30 días;
//! sin corpus, `sin_fuentes`), ontología, geografía SVG determinista,
//! historia, facciones, elenco y sellado de canon. Contrato completo:
//! encargo §6 y Anexo K. Regla de determinismo: misma semilla, mismo
//! mundo, byte a byte.
//!
//! El borrador admite las cuatro operaciones del contrato — fijar,
//! reroldar, editar y descartar — y el sellado repara piezas incoherentes
//! con `rng.fork("repair")`.
//!
//! ```
//! use worldgen::{compilar, topic};
//! let uno = compilar("mercado-recuerdos", None, "Probadora", "semilla-a").unwrap();
//! let otro = compilar("mercado-recuerdos", None, "Probadora", "semilla-a").unwrap();
//! assert_eq!(uno.sellado, otro.sellado);
//! assert_eq!(topic::TOPICOS.len(), 20);
//! ```

/// Versión del pipeline del compilador de mundos.
pub const PIPELINE_VERSION: u32 = 2;

pub mod factions;
pub mod geography;
pub mod history;
pub mod lexicon;
pub mod ontology;

/// Escenarios de partida (migrado de `lv-core::presets`, §4). El compilador
/// de mundos (tópico → mundo sellado) es la vía principal de MundoRol.
pub mod presets;

pub mod research;
pub mod seal;
pub mod topic;

pub use seal::{Borrador, Compilado, Error, Ley, Personaje, Seccion};

/// Compila un tópico en un mundo sellado y jugable. Determinista:
/// misma semilla y tópico, mismo `sellado`.
pub fn compilar(
    topico_id: &str,
    titulo: Option<&str>,
    jugador: &str,
    semilla: &str,
) -> Result<Compilado, Error> {
    let topico = topic::buscar(topico_id).ok_or(Error::TopicoDesconocido)?;
    let mut borrador = Borrador::nuevo(topico, semilla);
    if let Some(t) = titulo {
        borrador.titulo = t.to_string();
    }
    Ok(borrador.sellar(jugador))
}

/// Escape XML mínimo para los textos del mapa SVG.
pub(crate) fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    #[test]
    fn arranca() {
        assert_eq!(super::PIPELINE_VERSION, 2);
    }
}
