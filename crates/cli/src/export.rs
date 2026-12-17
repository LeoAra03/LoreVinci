use lv_engine::game::model::Run;
use lv_engine::game::text::escape_html;

pub fn bytes(run: &Run, fmt: &str) -> Option<(String, Vec<u8>)> {
    let slug = lv_engine::game::text::slug(&run.title);
    match fmt {
        "md" => Some((format!("{slug}.md"), lv_engine::game::book::manuscript(run).into_bytes())),
        "html" => Some((format!("{slug}.html"), html(run).into_bytes())),
        "epub" => Some((format!("{slug}.epub"), epub(run))),
        _ => None,
    }
}

fn html(run: &Run) -> String {
    let mut out = format!(
        "<!doctype html><meta charset=utf-8><title>{}</title><style>body{{max-width:38rem;margin:4rem auto;font:17px/1.7 Georgia,serif;background:#160a18;color:#f6ecd9}}h1,h2{{color:#f0b429}}p{{text-indent:1.4em;margin:0 0 1em}}</style><h1>{}</h1>",
        escape_html(&run.title),
        escape_html(&run.title)
    );
    for c in &run.chapters {
        out.push_str(&format!("<h2>{}</h2>", escape_html(&c.title)));
        for p in &c.paragraphs {
            out.push_str(&format!("<p>{}</p>", escape_html(p)));
        }
    }
    out
}

fn epub(run: &Run) -> Vec<u8> {
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    files.push(("mimetype".into(), b"application/epub+zip".to_vec()));
    files.push((
        "META-INF/container.xml".into(),
        br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#.to_vec(),
    ));

    let mut items = String::new();
    let mut spine = String::new();
    let mut nav = String::from(
        r#"<?xml version="1.0"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>Índice</title></head><body><h1>Índice</h1><ol>"#,
    );

    for (i, c) in run.chapters.iter().enumerate() {
        let name = format!("ch{}.xhtml", i + 1);
        let mut body = format!(
            "<?xml version=\"1.0\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>{0}</title></head><body><h2>{0}</h2>",
            escape_html(&c.title)
        );
        for p in &c.paragraphs {
            body.push_str(&format!("<p>{}</p>", escape_html(p)));
        }
        body.push_str("</body></html>");
        files.push((format!("OEBPS/{name}"), body.into_bytes()));
        items.push_str(&format!(
            r#"<item id="c{i}" href="{name}" media-type="application/xhtml+xml"/>"#
        ));
        spine.push_str(&format!(r#"<itemref idref="c{i}"/>"#));
        nav.push_str(&format!(r#"<li><a href="{name}">{}</a></li>"#, escape_html(&c.title)));
    }

    nav.push_str("</ol></body></html>");
    files.push(("OEBPS/nav.xhtml".into(), nav.into_bytes()));

    let opf = format!(
        r#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">lv-{}</dc:identifier><dc:title>{}</dc:title><dc:language>es</dc:language></metadata><manifest><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>{items}</manifest><spine>{spine}</spine></package>"#,
        run.id,
        escape_html(&run.title)
    );
    files.push(("OEBPS/content.opf".into(), opf.into_bytes()));

    zip_store(&files)
}

fn crc32(data: &[u8]) -> u32 {
    let mut c: u32 = 0xFFFF_FFFF;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            let m = (c & 1).wrapping_neg();
            c = (c >> 1) ^ (0xEDB8_8320 & m);
        }
    }
    !c
}

fn zip_store(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut central: Vec<u8> = Vec::new();

    for (name, data) in files {
        let offset = out.len() as u32;
        let crc = crc32(data);
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);

        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(name.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }

    let cd_off = out.len() as u32;
    let cd_len = central.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&cd_len.to_le_bytes());
    out.extend_from_slice(&cd_off.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}
