use super::scram::ScramClient;
use crate::stdlib::crypto::{bytes_to_hex, sha256_bytes};
use crate::stdlib::json::JsonVal;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static NONCE_SEQ: AtomicU64 = AtomicU64::new(1);

pub struct PgConn {
    stream: TcpStream,
}

impl PgConn {
    pub fn connect(
        endpoint: &str,
        user: &str,
        password: &str,
        database: &str,
    ) -> Result<Self, String> {
        let mut stream = TcpStream::connect(endpoint)
            .map_err(|e| format!("PostgreSQL: error conectando a '{}': {}", endpoint, e))?;
        let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));

        // StartupMessage (Protocol v3.0 = 196608)
        let mut startup_body = Vec::new();
        startup_body.extend_from_slice(&196608i32.to_be_bytes());
        push_cstring(&mut startup_body, "user");
        push_cstring(&mut startup_body, user);
        push_cstring(&mut startup_body, "database");
        push_cstring(&mut startup_body, database);
        startup_body.push(0);

        let total_len = (startup_body.len() + 4) as i32;
        stream
            .write_all(&total_len.to_be_bytes())
            .and_then(|_| stream.write_all(&startup_body))
            .and_then(|_| stream.flush())
            .map_err(|e| format!("PostgreSQL: fallo enviando StartupMessage: {}", e))?;

        let mut conn = Self { stream };
        conn.complete_auth(user, password)?;
        Ok(conn)
    }

    fn complete_auth(&mut self, user: &str, password: &str) -> Result<(), String> {
        let mut scram_state: Option<(ScramClient, String)> = None;
        let mut expected_server_sig: Option<String> = None;

        loop {
            let (tag, payload) = self.read_message()?;
            match tag {
                b'R' => {
                    if payload.len() < 4 {
                        return Err("PostgreSQL: mensaje Authentication truncado".into());
                    }
                    let auth_code = i32::from_be_bytes(payload[0..4].try_into().unwrap());
                    match auth_code {
                        0 => {} // AuthenticationOk
                        3 => {
                            // CleartextPassword
                            let mut body = Vec::with_capacity(password.len() + 1);
                            push_cstring(&mut body, password);
                            self.send_tagged(b'p', &body)?;
                        }
                        10 => {
                            // AuthenticationSASL (SCRAM-SHA-256)
                            let mechs = String::from_utf8_lossy(&payload[4..]);
                            if !mechs.contains("SCRAM-SHA-256") {
                                return Err(format!(
                                    "PostgreSQL: mecanismo SASL no soportado: {}",
                                    mechs
                                ));
                            }
                            let nonce = generate_client_nonce(user);
                            let (scram, initial_bytes) = ScramClient::new_initial(user, &nonce);
                            let mut sasl_init = Vec::new();
                            push_cstring(&mut sasl_init, "SCRAM-SHA-256");
                            sasl_init.extend_from_slice(&(initial_bytes.len() as i32).to_be_bytes());
                            sasl_init.extend_from_slice(&initial_bytes);
                            self.send_tagged(b'p', &sasl_init)?;
                            scram_state = Some((scram, nonce));
                        }
                        11 => {
                            // AuthenticationSASLContinue
                            let (scram, nonce) = scram_state
                                .as_ref()
                                .ok_or("PostgreSQL: SASLContinue inesperado")?;
                            let server_first = std::str::from_utf8(&payload[4..])
                                .map_err(|_| "PostgreSQL: SASLContinue UTF-8 inválido")?;
                            let (client_final, srv_sig) =
                                scram.process_server_first(password, nonce, server_first)?;
                            expected_server_sig = Some(srv_sig);
                            self.send_tagged(b'p', client_final.as_bytes())?;
                        }
                        12 => {
                            // AuthenticationSASLFinal
                            let server_final = std::str::from_utf8(&payload[4..])
                                .map_err(|_| "PostgreSQL: SASLFinal UTF-8 inválido")?;
                            if let Some(exp) = &expected_server_sig {
                                let want = format!("v={}", exp);
                                if !server_final.split(',').any(|p| p == want) {
                                    return Err(
                                        "PostgreSQL: firma final SCRAM del servidor inválida".into(),
                                    );
                                }
                            }
                        }
                        other => {
                            return Err(format!(
                                "PostgreSQL: tipo de autenticación {} no soportado",
                                other
                            ))
                        }
                    }
                }
                b'Z' => return Ok(()),
                b'E' => return Err(parse_pg_error(&payload)),
                _ => {} // 'S' ParameterStatus, 'K' BackendKeyData, 'N' NoticeResponse
            }
        }
    }

    pub fn simple_exec(&mut self, sql: &str) -> Result<u64, String> {
        let mut body = Vec::with_capacity(sql.len() + 1);
        push_cstring(&mut body, sql);
        self.send_tagged(b'Q', &body)?;

        let mut affected = 0u64;
        let mut err_opt: Option<String> = None;

        loop {
            let (tag, payload) = self.read_message()?;
            match tag {
                b'C' => {
                    affected = parse_command_tag_count(&payload);
                }
                b'E' => {
                    err_opt = Some(parse_pg_error(&payload));
                }
                b'Z' => break,
                _ => {}
            }
        }

        match err_opt {
            Some(e) => Err(e),
            None => Ok(affected),
        }
    }

    /// Ejecuta una consulta parametrizada (`$1, $2, ...`) mediante Extended Query Protocol,
    /// separando código SQL de datos para impedir cualquier inyección SQL.
    pub fn query_params(
        &mut self,
        sql: &str,
        params: &[String],
    ) -> Result<(u64, Vec<JsonVal>), String> {
        // 1. Parse ('P')
        let mut p_body = Vec::new();
        push_cstring(&mut p_body, ""); // unnamed statement
        push_cstring(&mut p_body, sql);
        p_body.extend_from_slice(&0i16.to_be_bytes()); // 0 pre-specified type OIDs

        // 2. Bind ('B')
        let mut b_body = Vec::new();
        push_cstring(&mut b_body, ""); // unnamed portal
        push_cstring(&mut b_body, ""); // unnamed statement
        b_body.extend_from_slice(&0i16.to_be_bytes()); // text format for all params
        b_body.extend_from_slice(&(params.len() as i16).to_be_bytes());
        for param in params {
            let bytes = param.as_bytes();
            b_body.extend_from_slice(&(bytes.len() as i32).to_be_bytes());
            b_body.extend_from_slice(bytes);
        }
        b_body.extend_from_slice(&0i16.to_be_bytes()); // text format for all result columns

        // 3. Describe ('D') portal ""
        let mut d_body = vec![b'P'];
        push_cstring(&mut d_body, "");

        // 4. Execute ('E') portal "", max_rows = 0 (all)
        let mut e_body = Vec::new();
        push_cstring(&mut e_body, "");
        e_body.extend_from_slice(&0i32.to_be_bytes());

        // Pipelined flush en un único paquete TCP para mínima latencia
        let mut batch = Vec::new();
        append_framed(&mut batch, b'P', &p_body);
        append_framed(&mut batch, b'B', &b_body);
        append_framed(&mut batch, b'D', &d_body);
        append_framed(&mut batch, b'E', &e_body);
        append_framed(&mut batch, b'S', &[]);

        self.stream
            .write_all(&batch)
            .and_then(|_| self.stream.flush())
            .map_err(|e| format!("PostgreSQL: error enviando consulta parametrizada: {}", e))?;

        let mut col_names: Vec<(String, i32)> = Vec::new();
        let mut rows: Vec<JsonVal> = Vec::new();
        let mut affected = 0u64;
        let mut err_opt: Option<String> = None;

        loop {
            let (tag, payload) = self.read_message()?;
            match tag {
                b'T' => {
                    col_names = parse_row_description(&payload);
                }
                b'D' => {
                    if let Some(row_obj) = parse_data_row(&payload, &col_names) {
                        rows.push(JsonVal::Obj(row_obj));
                    }
                }
                b'C' => {
                    affected = parse_command_tag_count(&payload);
                }
                b'E' => {
                    err_opt = Some(parse_pg_error(&payload));
                }
                b'Z' => break,
                _ => {}
            }
        }

        match err_opt {
            Some(e) => Err(e),
            None => Ok((affected, rows)),
        }
    }

    fn send_tagged(&mut self, tag: u8, body: &[u8]) -> Result<(), String> {
        let mut buf = Vec::with_capacity(body.len() + 5);
        append_framed(&mut buf, tag, body);
        self.stream
            .write_all(&buf)
            .and_then(|_| self.stream.flush())
            .map_err(|e| format!("PostgreSQL: error de escritura TCP: {}", e))
    }

    fn read_message(&mut self) -> Result<(u8, Vec<u8>), String> {
        let mut hdr = [0u8; 5];
        self.stream
            .read_exact(&mut hdr)
            .map_err(|e| format!("PostgreSQL: error leyendo cabecera: {}", e))?;
        let tag = hdr[0];
        let len = i32::from_be_bytes([hdr[1], hdr[2], hdr[3], hdr[4]]);
        if len < 4 {
            return Err("PostgreSQL: longitud de paquete inválida".into());
        }
        let body_len = (len - 4) as usize;
        let mut body = vec![0u8; body_len];
        if body_len > 0 {
            self.stream
                .read_exact(&mut body)
                .map_err(|e| format!("PostgreSQL: error leyendo cuerpo: {}", e))?;
        }
        Ok((tag, body))
    }
}

fn append_framed(buf: &mut Vec<u8>, tag: u8, body: &[u8]) {
    buf.push(tag);
    let len = (body.len() + 4) as i32;
    buf.extend_from_slice(&len.to_be_bytes());
    buf.extend_from_slice(body);
}

fn push_cstring(buf: &mut Vec<u8>, s: &str) {
    buf.extend_from_slice(s.as_bytes());
    buf.push(0);
}

fn generate_client_nonce(user: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let seq = NONCE_SEQ.fetch_add(1, Ordering::Relaxed);
    let seed = format!("{}:{}:{}:{}", user, std::process::id(), nanos, seq);
    bytes_to_hex(&sha256_bytes(seed.as_bytes()))[..24].to_string()
}

fn parse_pg_error(payload: &[u8]) -> String {
    let mut code = String::new();
    let mut msg = String::new();
    let mut pos = 0;
    while pos < payload.len() && payload[pos] != 0 {
        let field_type = payload[pos];
        pos += 1;
        let end = payload[pos..]
            .iter()
            .position(|&b| b == 0)
            .map(|p| pos + p)
            .unwrap_or(payload.len());
        let val = String::from_utf8_lossy(&payload[pos..end]).to_string();
        match field_type {
            b'C' => code = val,
            b'M' => msg = val,
            _ => {}
        }
        pos = end + 1;
    }
    format!("Error PostgreSQL [{}]: {}", code, msg)
}

fn parse_command_tag_count(payload: &[u8]) -> u64 {
    let end = payload
        .iter()
        .position(|&b| b == 0)
        .unwrap_or(payload.len());
    let tag_str = String::from_utf8_lossy(&payload[..end]);
    tag_str
        .split_whitespace()
        .last()
        .and_then(|n| n.parse::<u64>().ok())
        .unwrap_or(0)
}

fn parse_row_description(payload: &[u8]) -> Vec<(String, i32)> {
    if payload.len() < 2 {
        return Vec::new();
    }
    let count = i16::from_be_bytes([payload[0], payload[1]]) as usize;
    let mut cols = Vec::with_capacity(count);
    let mut pos = 2;
    for _ in 0..count {
        if pos >= payload.len() {
            break;
        }
        let end = match payload[pos..].iter().position(|&b| b == 0) {
            Some(rel) => pos + rel,
            None => break,
        };
        let name = String::from_utf8_lossy(&payload[pos..end]).to_string();
        pos = end + 1;
        if pos + 18 > payload.len() {
            break;
        }
        let type_oid = i32::from_be_bytes(payload[pos + 6..pos + 10].try_into().unwrap());
        pos += 18;
        cols.push((name, type_oid));
    }
    cols
}

fn parse_data_row(payload: &[u8], cols: &[(String, i32)]) -> Option<BTreeMap<String, JsonVal>> {
    if payload.len() < 2 {
        return None;
    }
    let count = i16::from_be_bytes([payload[0], payload[1]]) as usize;
    let mut pos = 2;
    let mut map = BTreeMap::new();

    for i in 0..count {
        if pos + 4 > payload.len() {
            break;
        }
        let col_len = i32::from_be_bytes(payload[pos..pos + 4].try_into().unwrap());
        pos += 4;
        let (col_name, oid) = cols
            .get(i)
            .cloned()
            .unwrap_or_else(|| (format!("col_{}", i), 25));

        if col_len < 0 {
            map.insert(col_name, JsonVal::Null);
        } else {
            let ulen = col_len as usize;
            if pos + ulen > payload.len() {
                break;
            }
            let raw = String::from_utf8_lossy(&payload[pos..pos + ulen]).to_string();
            pos += ulen;
            // Convertir tipos nativos de PostgreSQL (BOOL=16, INT2/4/8=21/23/20, FLOAT4/8/NUMERIC=700/701/1700)
            let jval = match oid {
                16 => JsonVal::Bool(raw == "t" || raw == "true"),
                20 | 21 | 23 | 700 | 701 | 1700 => raw
                    .parse::<f64>()
                    .map(JsonVal::Num)
                    .unwrap_or(JsonVal::Str(raw)),
                _ => JsonVal::Str(raw),
            };
            map.insert(col_name, jval);
        }
    }
    Some(map)
}
