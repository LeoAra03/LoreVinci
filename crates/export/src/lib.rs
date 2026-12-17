//! Exportación editorial offline de obras LoreVinci.
//!
//! EPUB 3 se escribe sin dependencias externas: `mimetype` es la primera
//! entrada ZIP, almacenada sin compresión, seguida de container.xml, nav, OPF
//! y XHTML por capítulo. DOCX usa OOXML y PDF 1.4 usa WinAnsi; ambos son
//! offline, tienen límites y rechazan pérdidas de datos.

use lv_engine::game::model::Run;
use lv_engine::game::text::{escape_html, slug};
use std::fmt::Write as _;

pub const EXPORT_VERSION: u32 = 1;
const MAX_EXPORT_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportError(pub String);

fn checked_output(filename: String, content: Vec<u8>) -> Result<(String, Vec<u8>), ExportError> {
    if content.len() > MAX_EXPORT_BYTES {
        return Err(ExportError(
            "el archivo final supera el límite de 16 MiB".into(),
        ));
    }
    Ok((filename, content))
}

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
        "md" => checked_output(format!("{file_slug}.md"), manuscript(run).into_bytes()),
        "html" => {
            validate_xml_run(run)?;
            checked_output(format!("{file_slug}.html"), html(run).into_bytes())
        }
        "epub" => {
            validate_xml_run(run)?;
            checked_output(format!("{file_slug}.epub"), epub(run))
        }
        "docx" => {
            validate_xml_run(run)?;
            checked_output(format!("{file_slug}.docx"), docx(run))
        }
        "pdf" => checked_output(format!("{file_slug}.pdf"), pdf(run)?),
        _ => Err(ExportError(
            "formato no compatible; usa md, html, epub, docx o pdf".into(),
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

fn valid_xml_character(character: char) -> bool {
    matches!(character as u32, 0x9 | 0xa | 0xd | 0x20..=0xd7ff | 0xe000..=0xfffd | 0x10000..=0x10ffff)
}

fn validate_xml_run(run: &Run) -> Result<(), ExportError> {
    let values = std::iter::once(run.id.as_str())
        .chain(std::iter::once(run.title.as_str()))
        .chain(run.chapters.iter().flat_map(|chapter| {
            std::iter::once(chapter.title.as_str())
                .chain(chapter.paragraphs.iter().map(String::as_str))
        }));
    if values
        .into_iter()
        .flat_map(str::chars)
        .any(|character| !valid_xml_character(character))
    {
        return Err(ExportError(
            "el texto contiene caracteres de control que XML no admite; no se modificó la obra"
                .into(),
        ));
    }
    Ok(())
}

fn xml_escape(value: &str) -> String {
    let valid: String = value
        .chars()
        .map(|character| character as u32)
        .filter(|code| matches!(*code, 0x9 | 0xa | 0xd | 0x20..=0xd7ff | 0xe000..=0xfffd | 0x10000..=0x10ffff))
        .filter_map(char::from_u32)
        .collect();
    escape_html(&valid)
}

fn word_paragraph(text: &str, style: &str) -> String {
    format!(
        "<w:p><w:pPr><w:pStyle w:val=\"{style}\"/></w:pPr><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
        xml_escape(text)
    )
}

fn docx(run: &Run) -> Vec<u8> {
    let mut document = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"><w:body>",
    );
    document.push_str(&word_paragraph(&run.title, "Title"));
    for chapter in &run.chapters {
        document.push_str(&word_paragraph(&chapter.title, "Heading1"));
        for paragraph in &chapter.paragraphs {
            document.push_str(&word_paragraph(paragraph, "Normal"));
        }
    }
    document.push_str("<w:sectPr><w:pgSz w:w=\"12240\" w:h=\"15840\"/><w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\" w:left=\"1440\" w:header=\"720\" w:footer=\"720\" w:gutter=\"0\"/></w:sectPr></w:body></w:document>");
    let content_types = br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/></Types>"#.to_vec();
    let root_relationships = br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#.to_vec();
    let document_relationships = br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#.to_vec();
    let styles = br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Times New Roman" w:hAnsi="Times New Roman"/><w:sz w:val="24"/></w:rPr></w:rPrDefault></w:docDefaults><w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/></w:style><w:style w:type="paragraph" w:styleId="Title"><w:name w:val="Title"/><w:basedOn w:val="Normal"/><w:rPr><w:b/><w:sz w:val="36"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/><w:keepNext/><w:rPr><w:b/><w:sz w:val="28"/></w:rPr></w:style></w:styles>"#.to_vec();
    let files = vec![
        ("[Content_Types].xml".to_string(), content_types),
        ("_rels/.rels".to_string(), root_relationships),
        ("word/document.xml".to_string(), document.into_bytes()),
        ("word/styles.xml".to_string(), styles),
        (
            "word/_rels/document.xml.rels".to_string(),
            document_relationships,
        ),
    ];
    zip_store(&files)
}

fn win_ansi(character: char) -> Option<u8> {
    let code = character as u32;
    if code <= 0x7f || (0xa0..=0xff).contains(&code) {
        return Some(code as u8);
    }
    Some(match character {
        '€' => 0x80,
        '‚' => 0x82,
        'ƒ' => 0x83,
        '„' => 0x84,
        '…' => 0x85,
        '†' => 0x86,
        '‡' => 0x87,
        'ˆ' => 0x88,
        '‰' => 0x89,
        'Š' => 0x8a,
        '‹' => 0x8b,
        'Œ' => 0x8c,
        'Ž' => 0x8e,
        '‘' => 0x91,
        '’' => 0x92,
        '“' => 0x93,
        '”' => 0x94,
        '•' => 0x95,
        '–' => 0x96,
        '—' => 0x97,
        '˜' => 0x98,
        '™' => 0x99,
        'š' => 0x9a,
        '›' => 0x9b,
        'œ' => 0x9c,
        'ž' => 0x9e,
        'Ÿ' => 0x9f,
        _ => return None,
    })
}

fn wrap_pdf_text(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let word_len = word.chars().count();
        if !line.is_empty() && line.chars().count() + 1 + word_len <= max_chars {
            line.push(' ');
            line.push_str(word);
        } else {
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            if word_len <= max_chars {
                line.push_str(word);
            } else {
                let chars: Vec<char> = word.chars().collect();
                for chunk in chars.chunks(max_chars) {
                    lines.push(chunk.iter().collect());
                }
            }
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

fn pdf(run: &Run) -> Result<Vec<u8>, ExportError> {
    let mut pages: Vec<Vec<(String, u8)>> = vec![Vec::new()];
    let mut current_y = 744i32;
    let mut push_line = |text: String, size: u8| {
        let line_height = if size > 12 { 20 } else { 15 };
        if current_y - line_height < 50 {
            pages.push(Vec::new());
            current_y = 744;
        }
        if let Some(page) = pages.last_mut() {
            page.push((text, size));
        }
        current_y -= line_height;
    };
    for line in wrap_pdf_text(&run.title, 84) {
        push_line(line, 18);
    }
    push_line(String::new(), 11);
    for chapter in &run.chapters {
        for line in wrap_pdf_text(&chapter.title, 84) {
            push_line(line, 16);
        }
        push_line(String::new(), 11);
        for paragraph in &chapter.paragraphs {
            for line in wrap_pdf_text(paragraph, 92) {
                push_line(line, 11);
            }
            push_line(String::new(), 11);
        }
    }
    let mut content_streams = Vec::new();
    for page in &pages {
        let mut stream = String::from("BT\n");
        let mut y = 744i32;
        for (line, size) in page {
            if !line.is_empty() {
                let mut encoded = String::with_capacity(line.len() * 2);
                for character in line.chars() {
                    let byte = win_ansi(character).ok_or_else(|| ExportError(format!(
                        "el PDF con Helvetica no puede representar U+{:04X}; conserva el texto y exporta DOCX/EPUB",
                        character as u32
                    )))?;
                    let _ = write!(encoded, "{byte:02X}");
                }
                let _ = writeln!(stream, "/F1 {size} Tf 1 0 0 1 54 {y} Tm <{encoded}> Tj");
            }
            y -= if *size > 12 { 20 } else { 15 };
        }
        stream.push_str("ET\n");
        content_streams.push(stream.into_bytes());
    }

    let page_count = content_streams.len();
    let object_count = 3 + page_count * 2;
    let mut objects: Vec<Vec<u8>> = Vec::with_capacity(object_count);
    objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    let kids: String = (0..page_count)
        .map(|index| format!("{} 0 R ", 4 + index * 2))
        .collect();
    objects.push(format!("<< /Type /Pages /Kids [{kids}] /Count {page_count} >>").into_bytes());
    objects.push(
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    );
    for (index, stream) in content_streams.into_iter().enumerate() {
        let content_id = 5 + index * 2;
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> >> /Contents {content_id} 0 R >>"
        ).into_bytes());
        let mut content_object = format!("<< /Length {} >>\nstream\n", stream.len()).into_bytes();
        content_object.extend_from_slice(&stream);
        content_object.extend_from_slice(b"endstream");
        objects.push(content_object);
    }
    let mut output = b"%PDF-1.4\n% LoreVinci offline export\n".to_vec();
    let mut offsets = Vec::with_capacity(objects.len());
    for (index, object) in objects.iter().enumerate() {
        offsets.push(output.len());
        output.extend_from_slice(format!("{} 0 obj\n", index + 1).as_bytes());
        output.extend_from_slice(object);
        output.extend_from_slice(b"\nendobj\n");
    }
    let xref_offset = output.len();
    output.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
    output.extend_from_slice(b"0000000000 65535 f \n");
    for offset in offsets {
        output.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    output.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    Ok(output)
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
    fn docx_contiene_partes_ooxml_zip_y_preserva_el_manuscrito() {
        let (_, archive) = bytes(&sample(), "docx").expect("DOCX generado");
        let entries = entries_from_stored_zip(&archive);
        let names: Vec<&str> = entries.iter().map(|entry| entry.0.as_str()).collect();
        assert!(names.contains(&"[Content_Types].xml"));
        assert!(names.contains(&"_rels/.rels"));
        assert!(names.contains(&"word/document.xml"));
        assert!(names.contains(&"word/styles.xml"));
        assert!(names.contains(&"word/_rels/document.xml.rels"));
        let document = entries
            .iter()
            .find(|entry| entry.0 == "word/document.xml")
            .expect("document.xml");
        let document = String::from_utf8_lossy(&document.1);
        assert!(document.contains("Capítulo &lt;uno&gt;"));
        assert!(document.contains("Texto que debe sobrevivir sin pérdida."));
    }

    fn hex_win_ansi(text: &str) -> String {
        text.chars()
            .map(|character| format!("{:02X}", win_ansi(character).expect("WinAnsi sample")))
            .collect()
    }

    #[test]
    fn pdf_14_tiene_xref_valido_paginas_y_texto_winansi() {
        let run = sample();
        let (_, document) = bytes(&run, "pdf").expect("PDF generado");
        let text = String::from_utf8(document.clone()).expect("PDF generado como ASCII");
        assert!(text.starts_with("%PDF-1.4\n"));
        assert!(text.ends_with("%%EOF\n"));
        assert_eq!(text.matches("/Type /Page ").count(), 1);
        assert!(text.contains(&format!(
            "<{}> Tj",
            hex_win_ansi("Texto que debe sobrevivir sin pérdida.")
        )));
        let xref = text.find("xref\n").expect("xref existe");
        let startxref = text.rfind("startxref\n").expect("startxref existe");
        let declared = text[startxref + "startxref\n".len()..]
            .lines()
            .next()
            .expect("xref offset")
            .parse::<usize>()
            .expect("offset numérico");
        assert_eq!(declared, xref);
        let mut lines = text[xref..].lines();
        assert_eq!(lines.next(), Some("xref"));
        let count = lines
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .and_then(|value| value.parse::<usize>().ok())
            .expect("xref count");
        assert_eq!(count, 6);
        let free_entry = lines.next().expect("xref free row");
        assert!(free_entry.contains("f"));
        let offsets: Vec<usize> = lines
            .take(count - 1)
            .map(|line| {
                line.split_whitespace()
                    .next()
                    .expect("xref row")
                    .parse()
                    .expect("xref offset")
            })
            .collect();
        for (index, offset) in offsets.iter().enumerate() {
            assert!(text[*offset..].starts_with(&format!("{} 0 obj", index + 1)));
        }
    }

    #[test]
    fn pdf_pagina_y_rechaza_un_caracter_que_la_fuente_no_puede_representar() {
        let mut run = sample();
        run.chapters[0].paragraphs = vec!["línea con acentos ".repeat(700)];
        let (_, document) = bytes(&run, "pdf").expect("PDF paginado");
        let text = String::from_utf8_lossy(&document);
        assert!(text.matches("/Type /Page ").count() > 1);
        run.chapters[0].paragraphs = vec!["texto 漢字".into()];
        assert!(
            bytes(&run, "pdf").is_err(),
            "no debe silenciar pérdida de glifos"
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
        assert!(bytes(&run, "unknown").is_err());
        run.chapters[0].paragraphs[0].push('\0');
        assert!(
            bytes(&run, "docx").is_err(),
            "XML inválido no debe truncar el texto"
        );
        run.chapters[0].paragraphs[0].pop();
        run.chapters.clear();
        assert!(bytes(&run, "epub").is_err());
    }
}
