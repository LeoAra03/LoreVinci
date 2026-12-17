//! Compilador de mundos de LoreVinci (MundoRol).
//!
//! Convierte un tópico en un mundo completo y sellado: normalización,
//! investigación desde corpus local (con caché opcional), ontología,
//! geografía SVG determinista, historia, facciones, elenco y sellado de
//! canon. Contrato completo: encargo §6 y Anexo K. Regla de determinismo:
//! misma semilla, mismo mundo, byte a byte.

/// Versión del pipeline del compilador de mundos.
pub const PIPELINE_VERSION: u32 = 1;

/// Escenarios de partida (migrado de `lv-core::presets`, §4). F4 lo sustituye
/// por el compilador de mundos completo (tópico → mundo sellado).
pub mod presets;

#[cfg(test)]
mod tests {
    #[test]
    fn arranca() {
        assert_eq!(super::PIPELINE_VERSION, 1);
    }
}
