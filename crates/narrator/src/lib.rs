//! Narrador procedural de LoreVinci.
//!
//! Cuatro capas (encargo §5.8): esqueleto de escena por gramática, bancos de
//! texto tipados (`assets/banks/`, Anexo B), voz por NPC y medidor de estilo
//! con regeneración acotada (Anexos G y H). Si el usuario configura un
//! endpoint externo, el texto sustituye a la prosa pero pasa por el mismo
//! medidor; el estado lo calcula siempre el motor.

/// Versión del narrador procedural.
pub const NARRATOR_VERSION: u32 = 1;

#[cfg(test)]
mod tests {
    #[test]
    fn arranca() {
        assert_eq!(super::NARRATOR_VERSION, 1);
    }
}
