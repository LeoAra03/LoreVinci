//! Utilidades de texto para emular las operaciones de cadena de JavaScript
//! sobre UTF-16 (`slice`) y la normalización NFD + borrado de marcas.

/// `s.slice(a, b)` de JavaScript, en unidades UTF-16.
/// `a` negativo cuenta desde el final; `b` None = hasta el final.
pub fn slice16(s: &str, a: i64, b: Option<i64>) -> String {
    let units: Vec<u16> = s.encode_utf16().collect();
    let len = units.len() as i64;
    let start = if a < 0 { (len + a).max(0) } else { a.min(len) } as usize;
    let end = match b {
        None => units.len(),
        Some(e) => {
            let e = if e < 0 { (len + e).max(0) } else { e.min(len) } as usize;
            e.max(start)
        }
    };
    String::from_utf16_lossy(&units[start.min(units.len())..end.min(units.len())])
}

/// Plegado equivalente a `toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '')`
/// para el rango latino que procesa el motor (español): minúsculas + decomposición
/// de precompuestos + eliminación de marcas combinantes.
pub fn fold_normalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if ('\u{0300}'..='\u{036f}').contains(&c) {
            continue; // marcas combinantes: se eliminan como en el JS
        }
        for lc in c.to_lowercase() {
            match lc {
                'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => out.push('a'),
                'é' | 'è' | 'ê' | 'ë' => out.push('e'),
                'í' | 'ì' | 'î' | 'ï' => out.push('i'),
                'ó' | 'ò' | 'ô' | 'ö' | 'õ' => out.push('o'),
                'ú' | 'ù' | 'û' | 'ü' => out.push('u'),
                'ñ' => out.push('n'),
                'ç' => out.push('c'),
                'ý' | 'ÿ' => out.push('y'),
                other => out.push(other),
            }
        }
    }
    out
}
