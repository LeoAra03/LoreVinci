//! JSON mínimo (lectura/escritura) para las herramientas de suministro.
//! Sin dependencias: cubre lo que devuelven las APIs de OpenRouter y mail.gw.

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Value>),
    Obj(Vec<(String, Value)>),
}

impl Value {
    /// Acceso por ruta: `["choices", "0", "message", "content"]`.
    pub fn get(&self, path: &[&str]) -> Option<&Value> {
        let mut cur = self;
        for seg in path {
            cur = match cur {
                Value::Obj(fields) => fields.iter().find(|(k, _)| k == seg).map(|(_, v)| v)?,
                Value::Arr(items) => {
                    let i: usize = seg.parse().ok()?;
                    items.get(i)?
                }
                _ => return None,
            };
        }
        Some(cur)
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }
}

pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn parse(input: &str) -> Result<Value, String> {
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0usize;
    let v = value(&chars, &mut i)?;
    Ok(v)
}

fn ws(c: &[char], i: &mut usize) {
    while *i < c.len() && c[*i].is_whitespace() {
        *i += 1;
    }
}

fn value(c: &[char], i: &mut usize) -> Result<Value, String> {
    ws(c, i);
    match c.get(*i) {
        Some('{') => object(c, i),
        Some('[') => array(c, i),
        Some('"') => Ok(Value::Str(string(c, i)?)),
        Some('t') => lit(c, i, "true", Value::Bool(true)),
        Some('f') => lit(c, i, "false", Value::Bool(false)),
        Some('n') => lit(c, i, "null", Value::Null),
        Some(_) => number(c, i),
        None => Err("fin inesperado".into()),
    }
}

fn lit(c: &[char], i: &mut usize, s: &str, v: Value) -> Result<Value, String> {
    for ch in s.chars() {
        if c.get(*i) != Some(&ch) {
            return Err(format!("literal inválido: {s}"));
        }
        *i += 1;
    }
    Ok(v)
}

fn number(c: &[char], i: &mut usize) -> Result<Value, String> {
    let start = *i;
    while *i < c.len() && (c[*i].is_ascii_digit() || "+-.eE".contains(c[*i])) {
        *i += 1;
    }
    let s: String = c[start..*i].iter().collect();
    s.parse::<f64>().map(Value::Num).map_err(|_| format!("número inválido: {s}"))
}

fn string(c: &[char], i: &mut usize) -> Result<String, String> {
    if c.get(*i) != Some(&'"') {
        return Err("se esperaba cadena".into());
    }
    *i += 1;
    let mut out = String::new();
    while *i < c.len() {
        match c[*i] {
            '"' => {
                *i += 1;
                return Ok(out);
            }
            '\\' => {
                *i += 1;
                match c.get(*i) {
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('/') => out.push('/'),
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some('b') => out.push('\u{8}'),
                    Some('f') => out.push('\u{c}'),
                    Some('u') => {
                        let h: String = c.get(*i + 1..*i + 5).unwrap_or(&[]).iter().collect();
                        let code = u32::from_str_radix(&h, 16)
                            .map_err(|_| "\\u inválido".to_string())?;
                        out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                        *i += 4;
                    }
                    _ => return Err("escape inválido".into()),
                }
                *i += 1;
            }
            ch => {
                out.push(ch);
                *i += 1;
            }
        }
    }
    Err("cadena sin cerrar".into())
}

fn array(c: &[char], i: &mut usize) -> Result<Value, String> {
    *i += 1;
    let mut items = Vec::new();
    ws(c, i);
    if c.get(*i) == Some(&']') {
        *i += 1;
        return Ok(Value::Arr(items));
    }
    loop {
        items.push(value(c, i)?);
        ws(c, i);
        match c.get(*i) {
            Some(',') => *i += 1,
            Some(']') => {
                *i += 1;
                return Ok(Value::Arr(items));
            }
            _ => return Err("array mal formado".into()),
        }
    }
}

fn object(c: &[char], i: &mut usize) -> Result<Value, String> {
    *i += 1;
    let mut fields = Vec::new();
    ws(c, i);
    if c.get(*i) == Some(&'}') {
        *i += 1;
        return Ok(Value::Obj(fields));
    }
    loop {
        ws(c, i);
        let k = string(c, i)?;
        ws(c, i);
        if c.get(*i) != Some(&':') {
            return Err("se esperaba ':'".into());
        }
        *i += 1;
        let v = value(c, i)?;
        fields.push((k, v));
        ws(c, i);
        match c.get(*i) {
            Some(',') => *i += 1,
            Some('}') => {
                *i += 1;
                return Ok(Value::Obj(fields));
            }
            _ => return Err("objeto mal formado".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_y_ruta() {
        let v = parse(r#"{"choices":[{"message":{"content":"hola \"mundo\""}}],"n":3}"#).unwrap();
        assert_eq!(
            v.get(&["choices", "0", "message", "content"]).and_then(|x| x.as_str()),
            Some("hola \"mundo\"")
        );
        assert_eq!(v.get(&["n"]), Some(&Value::Num(3.0)));
    }

    #[test]
    fn escape_y_parse_roundtrip() {
        let s = "línea\ncon \"comillas\" y \\barra\t\tñ";
        let e = escape(s);
        let v = parse(&format!("\"{}\"", e)).unwrap();
        assert_eq!(v.as_str(), Some(s));
    }
}
