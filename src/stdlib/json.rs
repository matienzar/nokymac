use crate::runtime::vm::Value;
use std::collections::BTreeMap;

/// Árbol JSON en memoria con objetos sobre `BTreeMap` para garantizar orden canónico de claves.
#[derive(Debug, Clone, PartialEq)]
pub enum JsonVal {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<JsonVal>),
    Obj(BTreeMap<String, JsonVal>),
}

pub fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

impl JsonVal {
    pub fn to_canonical_string(&self) -> String {
        match self {
            JsonVal::Null => "null".into(),
            JsonVal::Bool(b) => b.to_string(),
            JsonVal::Num(n) => {
                if n.fract() == 0.0 && n.abs() < (i64::MAX as f64) {
                    (*n as i64).to_string()
                } else {
                    n.to_string()
                }
            }
            JsonVal::Str(s) => escape_json_str(s),
            JsonVal::Arr(items) => {
                let parts: Vec<String> = items.iter().map(|v| v.to_canonical_string()).collect();
                format!("[{}]", parts.join(","))
            }
            JsonVal::Obj(map) => {
                let parts: Vec<String> = map
                    .iter()
                    .map(|(k, v)| format!("{}:{}", escape_json_str(k), v.to_canonical_string()))
                    .collect();
                format!("{{{}}}", parts.join(","))
            }
        }
    }
}

/// Convierte cualquier `Value` de Nokyma a JSON canónico determinista (claves ordenadas).
pub fn value_to_canonical_json(val: &Value) -> String {
    match val {
        Value::Unit => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Int(i) => i.to_string(),
        Value::Float(f) => f.to_string(),
        Value::String(s) => escape_json_str(s),
        Value::List(items) => {
            let parts: Vec<String> = items.iter().map(value_to_canonical_json).collect();
            format!("[{}]", parts.join(","))
        }
        Value::Struct { fields, .. } => {
            let mut sorted: Vec<(&String, &Value)> = fields.iter().collect();
            sorted.sort_by_key(|(k, _)| *k);
            let parts: Vec<String> = sorted
                .into_iter()
                .map(|(k, v)| format!("{}:{}", escape_json_str(k), value_to_canonical_json(v)))
                .collect();
            format!("{{{}}}", parts.join(","))
        }
        Value::Enum { variant, args, .. } => {
            if args.is_empty() {
                format!("{{\"tag\":{}}}", escape_json_str(variant))
            } else {
                let parts: Vec<String> = args.iter().map(value_to_canonical_json).collect();
                format!(
                    "{{\"args\":[{}],\"tag\":{}}}",
                    parts.join(","),
                    escape_json_str(variant)
                )
            }
        }
        other => escape_json_str(&format!("{:?}", other)),
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    src: &'a str,
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            bytes: src.as_bytes(),
            src,
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b' ' | b'\t' | b'\n' | b'\r')
        {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_value(&mut self) -> Result<JsonVal, String> {
        self.skip_ws();
        match self.peek() {
            Some(b'"') => self.parse_string().map(JsonVal::Str),
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b't') => {
                if self.src[self.pos..].starts_with("true") {
                    self.pos += 4;
                    Ok(JsonVal::Bool(true))
                } else {
                    Err("JSON inválido esperando 'true'".into())
                }
            }
            Some(b'f') => {
                if self.src[self.pos..].starts_with("false") {
                    self.pos += 5;
                    Ok(JsonVal::Bool(false))
                } else {
                    Err("JSON inválido esperando 'false'".into())
                }
            }
            Some(b'n') => {
                if self.src[self.pos..].starts_with("null") {
                    self.pos += 4;
                    Ok(JsonVal::Null)
                } else {
                    Err("JSON inválido esperando 'null'".into())
                }
            }
            Some(c) if c == b'-' || c.is_ascii_digit() => self.parse_number(),
            _ => Err("JSON inválido: token inesperado".into()),
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        if self.peek() != Some(b'"') {
            return Err("Se esperaba '\"' en JSON".into());
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let rest = &self.src[self.pos..];
            let ch = rest.chars().next().ok_or("Fin inesperado en string JSON")?;
            self.pos += ch.len_utf8();
            match ch {
                '"' => return Ok(out),
                '\\' => {
                    let esc = self.src[self.pos..]
                        .chars()
                        .next()
                        .ok_or("Escape incompleto en JSON")?;
                    self.pos += esc.len_utf8();
                    match esc {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'b' => out.push('\u{0008}'),
                        'f' => out.push('\u{000c}'),
                        'u' => {
                            if self.pos + 4 > self.bytes.len() {
                                return Err("Escape \\uXXXX incompleto en JSON".into());
                            }
                            let hex = &self.src[self.pos..self.pos + 4];
                            self.pos += 4;
                            let code = u32::from_str_radix(hex, 16)
                                .map_err(|_| "Hex inválido en \\uXXXX")?;
                            let decoded = char::from_u32(code)
                                .ok_or("Código Unicode inválido en \\uXXXX")?;
                            out.push(decoded);
                        }
                        other => return Err(format!("Secuencia de escape JSON inválida: \\{}", other)),
                    }
                }
                c => out.push(c),
            }
        }
        Err("Cadena JSON sin cerrar".into())
    }

    fn parse_number(&mut self) -> Result<JsonVal, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || matches!(c, b'.' | b'e' | b'E' | b'+' | b'-') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let slice = &self.src[start..self.pos];
        let num = slice
            .parse::<f64>()
            .map_err(|_| format!("Número JSON inválido: '{}'", slice))?;
        Ok(JsonVal::Num(num))
    }

    fn parse_array(&mut self) -> Result<JsonVal, String> {
        self.pos += 1; // '['
        self.skip_ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JsonVal::Arr(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b']') => {
                    self.pos += 1;
                    return Ok(JsonVal::Arr(items));
                }
                _ => return Err("Se esperaba ',' o ']' en array JSON".into()),
            }
        }
    }

    fn parse_object(&mut self) -> Result<JsonVal, String> {
        self.pos += 1; // '{'
        self.skip_ws();
        let mut map = BTreeMap::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JsonVal::Obj(map));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err("Se esperaba ':' tras clave de objeto JSON".into());
            }
            self.pos += 1;
            let val = self.parse_value()?;
            map.insert(key, val);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(JsonVal::Obj(map));
                }
                _ => return Err("Se esperaba ',' o '}' en objeto JSON".into()),
            }
        }
    }
}

pub fn parse_json_str(raw: &str) -> Result<JsonVal, String> {
    let mut parser = JsonParser::new(raw);
    let val = parser.parse_value()?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err("JSON inválido: contenido sobrante tras la raíz".into());
    }
    Ok(val)
}

fn get_obj_field(raw: &str, key: &str) -> Result<Option<JsonVal>, String> {
    match parse_json_str(raw)? {
        JsonVal::Obj(mut map) => Ok(map.remove(key)),
        _ => Err("Se esperaba un objeto JSON '{...}'".into()),
    }
}

pub fn try_call_json(func_name: &str, args: &[Value]) -> Option<Result<Value, String>> {
    match func_name {
        "json_stringify" => Some(match args.first() {
            Some(v) => Ok(Value::String(value_to_canonical_json(v))),
            None => Err("json_stringify espera 1 argumento".into()),
        }),
        "json_valid" => Some(match args.first() {
            Some(Value::String(s)) => Ok(Value::Bool(parse_json_str(s).is_ok())),
            _ => Err("json_valid espera (String)".into()),
        }),
        "json_canonicalize" => Some(match args.first() {
            Some(Value::String(s)) => parse_json_str(s).map(|v| Value::String(v.to_canonical_string())),
            _ => Err("json_canonicalize espera (String)".into()),
        }),
        "json_has_key" => Some(match (args.first(), args.get(1)) {
            (Some(Value::String(raw)), Some(Value::String(key))) => {
                get_obj_field(raw, key).map(|opt| Value::Bool(opt.is_some()))
            }
            _ => Err("json_has_key espera (String, String)".into()),
        }),
        "json_get_str" => Some(match (args.first(), args.get(1)) {
            (Some(Value::String(raw)), Some(Value::String(key))) => match get_obj_field(raw, key) {
                Ok(Some(JsonVal::Str(s))) => Ok(Value::String(s)),
                Ok(Some(_)) => Err(format!("El campo JSON '{}' no es String", key)),
                Ok(None) => Err(format!("Clave JSON '{}' no encontrada", key)),
                Err(e) => Err(e),
            },
            _ => Err("json_get_str espera (String, String)".into()),
        }),
        "json_get_int" => Some(match (args.first(), args.get(1)) {
            (Some(Value::String(raw)), Some(Value::String(key))) => match get_obj_field(raw, key) {
                Ok(Some(JsonVal::Num(n))) => Ok(Value::Int(n as i64)),
                Ok(Some(_)) => Err(format!("El campo JSON '{}' no es numérico", key)),
                Ok(None) => Err(format!("Clave JSON '{}' no encontrada", key)),
                Err(e) => Err(e),
            },
            _ => Err("json_get_int espera (String, String)".into()),
        }),
        "json_get_float" => Some(match (args.first(), args.get(1)) {
            (Some(Value::String(raw)), Some(Value::String(key))) => match get_obj_field(raw, key) {
                Ok(Some(JsonVal::Num(n))) => Ok(Value::Float(n)),
                Ok(Some(_)) => Err(format!("El campo JSON '{}' no es numérico", key)),
                Ok(None) => Err(format!("Clave JSON '{}' no encontrada", key)),
                Err(e) => Err(e),
            },
            _ => Err("json_get_float espera (String, String)".into()),
        }),
        "json_get_bool" => Some(match (args.first(), args.get(1)) {
            (Some(Value::String(raw)), Some(Value::String(key))) => match get_obj_field(raw, key) {
                Ok(Some(JsonVal::Bool(b))) => Ok(Value::Bool(b)),
                Ok(Some(_)) => Err(format!("El campo JSON '{}' no es Bool", key)),
                Ok(None) => Err(format!("Clave JSON '{}' no encontrada", key)),
                Err(e) => Err(e),
            },
            _ => Err("json_get_bool espera (String, String)".into()),
        }),
        "json_array_len" => Some(match args.first() {
            Some(Value::String(raw)) => match parse_json_str(raw) {
                Ok(JsonVal::Arr(items)) => Ok(Value::Int(items.len() as i64)),
                Ok(_) => Err("json_array_len: se esperaba un array JSON '[...]'".into()),
                Err(e) => Err(e),
            },
            _ => Err("json_array_len espera (String)".into()),
        }),
        "json_array_get" => Some(match (args.first(), args.get(1)) {
            (Some(Value::String(raw)), Some(Value::Int(idx))) => match parse_json_str(raw) {
                Ok(JsonVal::Arr(items)) => {
                    if *idx < 0 || (*idx as usize) >= items.len() {
                        Err(format!(
                            "json_array_get: índice {} fuera de rango (len={})",
                            idx,
                            items.len()
                        ))
                    } else {
                        Ok(Value::String(items[*idx as usize].to_canonical_string()))
                    }
                }
                Ok(_) => Err("json_array_get: se esperaba un array JSON '[...]'".into()),
                Err(e) => Err(e),
            },
            _ => Err("json_array_get espera (String, Int)".into()),
        }),
        _ => None,
    }
}
