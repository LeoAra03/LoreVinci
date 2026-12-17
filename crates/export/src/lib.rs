//! Exportación editorial offline de obras LoreVinci.
//!
//! EPUB 3 se escribe sin dependencias externas: `mimetype` es la primera
//! entrada ZIP, almacenada sin compresión, seguida de container.xml, nav, OPF
//! y XHTML por capítulo. PDF/DOCX quedan fuera de este alcance.

use lv_engine::game::model::Run;
use lv_engine::game::text::{escape_html, slug};

pub const EXPORT_VERSION: u32 = 1;
const MAX_EXPORT_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportError(pub String);

/// Entrega un archivo editorial serializado, listo para guardar localmente.
pub fn bytes(run: &Run, format: &str) -> Result<(String, Vec<u8>), ExportError> {
    if run.chapters.is_empty() {
        return Err(ExportError("la obra todavía no tiene capítulos".into()));
    }
    if run.chapters.len() > 4096 {
        return Err(ExportError(
            "la obra supera el límite de 4096 capítulos por archivo".into(),
        ));
    }
    let estimated = run.chapters.iter().fold(run.title.len(), |total, chapter| {
        let chapter_size = chapter
            .paragraphs
            .iter()
            .fold(chapter.title.len(), |size, paragraph| {
                size.saturating_add(paragraph.len())
            });
        total.saturating_add(chapter_size)
    });
    if estimated > MAX_EXPORT_BYTES {
        return Err(ExportError(
            "la obra supera el límite de exportación de 16 MiB".into(),
        ));
    }
    let generated_slug = slug(&run.title);
    let file_slug = if generated_slug.is_empty() {
        "obra"
    } else {
        &generated_slug
    };
    match format {
        "md" => Ok((format!("{file_slug}.md"), manuscript(run).into_bytes())),
        "html" => Ok((format!("{file_slug}.html"), html(run).into_bytes())),
        "epub" => Ok((format!("{file_slug}.epub"), epub(run))),
        _ => Err(ExportError(
            "formato no compatible; usa md, html o epub".into(),
        )),
    }
}

pub fn manuscript(run: &Run) -> String {
    let mut output = format!("# {}\n\n", run.title);
    for chapter in &run.chapters {
        output.push_str(&format!("## {}\n\n", chapter.title));
        for paragraph in &chapter.paragraphs {
            output.push_str(paragraph);
            output.push_str("\n\n");
        }
    }
    output
}

fn html(run: &Run) -> String {
    let mut output = format!(
        "<!doctype html><html lang=\"es\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><title>{}</title><style>body{{max-width:42rem;margin:3rem auto;padding:0 1rem;font:18px/1.75 Georgia,serif}}h1,h2{{line-height:1.2}}p{{text-indent:1.3em}}@media print{{body{{margin:0 auto}}}}</style></head><body><h1>{}</h1>",
        escape_html(&run.title),
        escape_html(&run.title),
    );
    for chapter in &run.chapters {
        output.push_str(&format!(
            "<section><h2>{}</h2>",
            escape_html(&chapter.title)
        ));
        for paragraph in &chapter.paragraphs {
            output.push_str(&format!("<p>{}</p>", escape_html(paragraph)));
        }
        output.push_str("</section>");
    }
    output.push_str("</body></html>");
    output
}

fn epub(run: &Run) -> Vec<u8> {
    let mut files = vec![
        ("mimetype".to_string(), b"application/epub+zip".to_vec()),
        (
            "META-INF/container.xml".to_string(),
            br#"<?xml version="1.0" encoding="UTF-8"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#.to_vec(),
        ),
    ];
    let mut manifest = String::new();
    let mut spine = String::new();
    let mut nav = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" lang=\"es\"><head><title>Índice</title></head><body><nav epub:type=\"toc\"><h1>Índice</h1><ol>");

    for (index, chapter) in run.chapters.iter().enumerate() {
        let filename = format!("chapter-{}.xhtml", index + 1);
        let mut content = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\" lang=\"es\"><head><title>{}</title></head><body><h1>{}</h1>",
            escape_html(&chapter.title),
            escape_html(&chapter.title),
        );
        for paragraph in &chapter.paragraphs {
            content.push_str(&format!("<p>{}</p>", escape_html(paragraph)));
        }
        content.push_str("</body></html>");
        files.push((format!("OEBPS/{filename}"), content.into_bytes()));
        manifest.push_str(&format!(
            "<item id=\"chapter-{0}\" href=\"{1}\" media-type=\"application/xhtml+xml\"/>",
            index + 1,
            filename,
        ));
        spine.push_str(&format!("<itemref idref=\"chapter-{}\"/>", index + 1));
        nav.push_str(&format!(
            "<li><a href=\"{filename}\">{}</a></li>",
            escape_html(&chapter.title),
        ));
    }
    nav.push_str("</ol></nav></body></html>");
    files.push(("OEBPS/nav.xhtml".into(), nav.into_bytes()));

    let opf = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"book-id\" xml:lang=\"es\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:identifier id=\"book-id\">lv-{}</dc:identifier><dc:title>{}</dc:title><dc:language>es</dc:language></metadata><manifest><item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>{manifest}</manifest><spine>{spine}</spine></package>",
        escape_html(&run.id),
        escape_html(&run.title),
    );
    files.push(("OEBPS/content.opf".into(), opf.into_bytes()));
    zip_store(&files)
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

fn zip_store(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut output = Vec::new();
    let mut central = Vec::new();
    for (name, data) in files {
        let offset = output.len() as u32;
        let name_bytes = name.as_bytes();
        let size = data.len() as u32;
        let checksum = crc32(data);
        output.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        output.extend_from_slice(&20u16.to_le_bytes()); // version
        output.extend_from_slice(&0u16.to_le_bytes()); // flags
        output.extend_from_slice(&0u16.to_le_bytes()); // stored, no compression
        output.extend_from_slice(&0u16.to_le_bytes()); // time
        output.extend_from_slice(&0x0021u16.to_le_bytes()); // 1980-01-01
        output.extend_from_slice(&checksum.to_le_bytes());
        output.extend_from_slice(&size.to_le_bytes());
        output.extend_from_slice(&size.to_le_bytes());
        output.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        output.extend_from_slice(&0u16.to_le_bytes()); // extra length
        output.extend_from_slice(name_bytes);
        output.extend_from_slice(data);

        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes()); // made by
        central.extend_from_slice(&20u16.to_le_bytes()); // needed
        central.extend_from_slice(&0u16.to_le_bytes()); // flags
        central.extend_from_slice(&0u16.to_le_bytes()); // stored
        central.extend_from_slice(&0u16.to_le_bytes()); // time
        central.extend_from_slice(&0x0021u16.to_le_bytes()); // 1980-01-01
        central.extend_from_slice(&checksum.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes()); // extra
        central.extend_from_slice(&0u16.to_le_bytes()); // comment
        central.extend_from_slice(&0u16.to_le_bytes()); // disk
        central.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        central.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name_bytes);
    }
    let central_offset = output.len() as u32;
    let central_size = central.len() as u32;
    output.extend_from_slice(&central);
    output.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    output.extend_from_slice(&0u16.to_le_bytes());
    output.extend_from_slice(&0u16.to_le_bytes());
    output.extend_from_slice(&(files.len() as u16).to_le_bytes());
    output.extend_from_slice(&(files.len() as u16).to_le_bytes());
    output.extend_from_slice(&central_size.to_le_bytes());
    output.extend_from_slice(&central_offset.to_le_bytes());
    output.extend_from_slice(&0u16.to_le_bytes());
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use lv_engine::game::model::{Chapter, Run};

    fn sample() -> Run {
        let mut run = Run {
            id: "obra-1".into(),
            title: "Luz & sal".into(),
            ..Run::default()
        };
        run.chapters.push(Chapter {
            id: "c1".into(),
            title: "Capítulo <uno>".into(),
            paragraphs: vec!["Texto que debe sobrevivir sin pérdida.".into()],
            ..Chapter::default()
        });
        run
    }

    fn entries_from_stored_zip(archive: &[u8]) -> Vec<(String, Vec<u8>)> {
        let mut offset = 0usize;
        let mut entries = Vec::new();
        while archive
            .get(offset..offset + 4)
            .is_some_and(|bytes| bytes == b"PK\x03\x04")
        {
            let read_u16 = |at: usize| u16::from_le_bytes([archive[at], archive[at + 1]]);
            let read_u32 = |at: usize| {
                u32::from_le_bytes([
                    archive[at],
                    archive[at + 1],
                    archive[at + 2],
                    archive[at + 3],
                ])
            };
            let method = read_u16(offset + 8);
            let checksum = read_u32(offset + 14);
            let compressed = read_u32(offset + 18) as usize;
            let uncompressed = read_u32(offset + 22) as usize;
            let name_len = read_u16(offset + 26) as usize;
            let extra_len = read_u16(offset + 28) as usize;
            assert_eq!(method, 0, "test EPUB uses stored entries");
            assert_eq!(compressed, uncompressed);
            let name_start = offset + 30;
            let data_start = name_start + name_len + extra_len;
            let data_end = data_start + uncompressed;
            let name = String::from_utf8(archive[name_start..name_start + name_len].to_vec())
                .expect("ZIP name");
            let data = archive[data_start..data_end].to_vec();
            assert_eq!(crc32(&data), checksum, "CRC of {name}");
            entries.push((name, data));
            offset = data_end;
        }
        assert_eq!(archive.get(offset..offset + 4), Some(&b"PK\x01\x02"[..]));
        assert!(archive.windows(4).any(|window| window == b"PK\x05\x06"));
        entries
    }

    #[test]
    fn epub_tiene_estructura_minima_y_mimetype_primero() {
        let (_, archive) = bytes(&sample(), "epub").expect("EPUB generado");
        assert_eq!(&archive[0..4], &0x0403_4b50u32.to_le_bytes());
        assert_eq!(
            u16::from_le_bytes([archive[8], archive[9]]),
            0,
            "mimetype stored"
        );
        let name_len = u16::from_le_bytes([archive[26], archive[27]]) as usize;
        let extra_len = u16::from_le_bytes([archive[28], archive[29]]) as usize;
        assert_eq!(&archive[30..30 + name_len], b"mimetype");
        let data_start = 30 + name_len + extra_len;
        assert_eq!(
            &archive[data_start..data_start + 20],
            b"application/epub+zip"
        );
        let entries = entries_from_stored_zip(&archive);
        assert_eq!(
            entries.first().map(|entry| entry.0.as_str()),
            Some("mimetype")
        );
        assert_eq!(
            entries.first().map(|entry| entry.1.as_slice()),
            Some(b"application/epub+zip".as_slice())
        );
        let names: Vec<&str> = entries.iter().map(|entry| entry.0.as_str()).collect();
        assert!(names.contains(&"META-INF/container.xml"));
        assert!(names.contains(&"OEBPS/content.opf"));
        assert!(names.contains(&"OEBPS/nav.xhtml"));
        assert!(names.contains(&"OEBPS/chapter-1.xhtml"));
        let chapter = entries
            .iter()
            .find(|entry| entry.0 == "OEBPS/chapter-1.xhtml")
            .expect("capítulo en ZIP");
        assert!(
            String::from_utf8_lossy(&chapter.1).contains("Texto que debe sobrevivir sin pérdida.")
        );
    }

    #[test]
    fn html_escapa_contenido_y_markdown_preserva_parrafos() {
        let run = sample();
        let (_, html) = bytes(&run, "html").expect("HTML generado");
        let html = String::from_utf8(html).expect("HTML UTF-8");
        assert!(html.contains("Capítulo &lt;uno&gt;"));
        let (_, markdown) = bytes(&run, "md").expect("Markdown generado");
        assert!(
            String::from_utf8_lossy(&markdown).contains("Texto que debe sobrevivir sin pérdida.")
        );
    }

    #[test]
    fn rechaza_formato_y_manuscrito_vacios_sin_perder_datos() {
        let mut run = sample();
        assert!(bytes(&run, "pdf").is_err());
        run.chapters.clear();
        assert!(bytes(&run, "epub").is_err());
    }
}
