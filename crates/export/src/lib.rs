//! Exportación de LoreVinci.
//!
//! Cinco formatos (Anexo M): Markdown, HTML autocontenido, DOCX OOXML
//! válido, EPUB 3 (zip propio: `mimetype` primero y sin comprimir, luego
//! `META-INF/container.xml` y `OEBPS/`) y PDF por hoja de impresión. Nombres
//! de archivo con slug, sin acentos ni espacios. El port del zip y el EPUB
//! existentes en `crates/cli/src/export.rs` llega con la F1c; este crate
//! conserva el contrato.

/// Versión del exportador.
pub const EXPORT_VERSION: u32 = 1;

#[cfg(test)]
mod tests {
    #[test]
    fn arranca() {
        assert_eq!(super::EXPORT_VERSION, 1);
    }
}
