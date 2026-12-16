//! Persistencia de LoreVinci.
//!
//! SQLite embebido (feature `bundled`) con FTS5, migraciones versionadas en
//! `migrations/` (Anexo A), escritura atómica por turno, bloqueo por
//! proyecto y copias de seguridad con rotación de cinco. El motor nunca ve
//! el almacenamiento: solo la capa de comandos.

/// Versión del esquema de datos.
pub const SCHEMA_VERSION: u32 = 1;

#[cfg(test)]
mod tests {
    #[test]
    fn arranca() {
        assert_eq!(super::SCHEMA_VERSION, 1);
    }
}
