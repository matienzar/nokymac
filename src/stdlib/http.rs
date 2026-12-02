use super::caps::{NativeHandle, NetCapData};
use crate::runtime::vm::{Value, VmLimits};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone)]
pub struct HttpListenerHandle(pub Arc<TcpListener>);

/// Token lineal de respuesta HTTP (`unique HttpReply`).
/// Si el handler sale temprano sin llamar a `http_respond(reply, ...)`,
/// `Drop` envía automáticamente `HTTP/1.1 500` y cierra el socket sin colgar al cliente.
pub struct HttpReplyInner {
    pub stream: Option<TcpStream>,
}

impl Drop for HttpReplyInner {
    fn drop(&mut self) {
        if let Some(mut stream) = self.stream.take() {
            let fallback = b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 18\r\nConnection: close\r\n\r\nauto_dropped_reply";
            let _ = stream.write_all(fallback);
            let _ = stream.flush();
        }
    }
}

#[derive(Clone)]
pub struct HttpReplyHandle(pub Arc<Mutex<HttpReplyInner>>);

fn borrow_net<'a>(val: Option<&'a Value>, fn_name: &str) -> Result<&'a NetCapData, String> {
    match val {
        Some(Value::Handle(NativeHandle::NetCap(c))) => Ok(c.as_ref()),
        _ => Err(format!("{}: se esperaba NetCap", fn_name)),
    }
}

fn parse_http_url(url: &str) -> Result<(String, String), String> {
    let without_scheme = url
        .strip_prefix("http://")
        .ok_or_else(|| format!("URL HTTP inválida (debe iniciar con http://): '{}'", url))?;
    let (host_port, path) = match without_scheme.split_once('/') {
        Some((hp, p)) => (hp.to_string(), format!("/{}", p)),
        None => (without_scheme.to_string(), "/".to_string()),
    };
    if !host_port.contains(':') {
        return Err(format!(
            "URL HTTP debe especificar puerto explícito (ej. host:8080): '{}'",
            url
        ));
    }
    Ok((host_port, path))
}

fn http_ok(status: i64, body: String) -> Value {
    Value::Enum {
        enum_name: "HttpResult".into(),
        variant: "HttpOk".into(),
        args: vec![Value::Int(status), Value::String(body)],
    }
}

fn http_err(reason: String) -> Value {
    Value::Enum {
        enum_name: "HttpResult".into(),
        variant: "HttpErr".into(),
        args: vec![Value::String(reason)],
    }
}

fn send_http_request(
    cap: &NetCapData,
    method: &str,
    url: &str,
    body: Option<&str>,
    token: Option<&str>,
    limits: &VmLimits,
) -> Value {
    let (host_port, path) = match parse_http_url(url) {
        Ok(pair) => pair,
        Err(e) => return http_err(e),
    };

    if !cap.allows(&host_port) {
        return http_err(format!(
            "Violación NetCap: conexión HTTP bloqueada hacia endpoint no autorizado '{}'",
            host_port
        ));
    }

    let mut stream = match TcpStream::connect(&host_port) {
        Ok(s) => s,
        Err(e) => return http_err(format!("Error conectando a '{}': {}", host_port, e)),
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    let payload = body.unwrap_or("");
    let auth_header = match token {
        Some(t) if !t.is_empty() => format!("X-Nokyma-Token: {}\r\n", t.replace(['\r', '\n'], "")),
        _ => String::new(),
    };
    let content_headers = if body.is_some() {
        format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            payload.len()
        )
    } else {
        "Content-Length: 0\r\n".to_string()
    };

    let req = format!(
        "{} {} HTTP/1.1\r\nHost: {}\r\n{}{}Connection: close\r\n\r\n{}",
        method, path, host_port, auth_header, content_headers, payload
    );

    if let Err(e) = stream.write_all(req.as_bytes()) {
        return http_err(format!("Error enviando petición HTTP: {}", e));
    }
    let _ = stream.flush();

    let mut reader = BufReader::new(stream);
    let mut status_line = String::new();
    if let Err(e) = reader.read_line(&mut status_line) {
        return http_err(format!("Error leyendo respuesta HTTP: {}", e));
    }
    let status_code = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(0);
    if status_code == 0 {
        return http_err("Respuesta HTTP malformada".into());
    }

    let mut content_len: Option<usize> = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                content_len = v.trim().parse::<usize>().ok();
            }
        }
    }

    let resp_body = if let Some(len) = content_len {
        if let Err(e) = limits.check_alloc(len, "HttpBody") {
            return http_err(e);
        }
        let mut buf = vec![0u8; len];
        if let Err(e) = reader.read_exact(&mut buf) {
            return http_err(format!("Error leyendo cuerpo HTTP: {}", e));
        }
        String::from_utf8_lossy(&buf).to_string()
    } else {
        let mut buf = Vec::new();
        let _ = reader.read_to_end(&mut buf);
        if let Err(e) = limits.check_alloc(buf.len(), "HttpBody") {
            return http_err(e);
        }
        String::from_utf8_lossy(&buf).to_string()
    };

    http_ok(status_code, resp_body)
}

fn write_http_reply(reply: HttpReplyHandle, status: i64, body: &str) -> Result<(), String> {
    let mut guard = reply.0.lock().unwrap();
    let mut stream = match guard.stream.take() {
        Some(s) => s,
        None => return Err("http_respond/http_json: la respuesta ya fue enviada".into()),
    };

    let reason = match status {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        422 => "Unprocessable Entity",
        500 => "Internal Server Error",
        _ => "Response",
    };
    let wire = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        reason,
        body.len(),
        body
    );
    stream
        .write_all(wire.as_bytes())
        .and_then(|_| stream.flush())
        .map_err(|e| format!("Error enviando respuesta HTTP: {}", e))
}

pub fn try_call_http(
    func_name: &str,
    mut args: Vec<Value>,
    limits: &VmLimits,
) -> Option<Result<Value, String>> {
    match func_name {
        "http_listen" => Some({
            let cap = match borrow_net(args.first(), "http_listen") {
                Ok(c) => c,
                Err(e) => return Some(Err(e)),
            };
            let bind_addr = match args.get(1) {
                Some(Value::String(a)) => a.clone(),
                _ => return Some(Err("http_listen espera (NetCap, String)".into())),
            };
            if !cap.allows(&bind_addr) {
                return Some(Err(format!(
                    "Violación NetCap: no autorizado a escuchar en '{}'",
                    bind_addr
                )));
            }
            TcpListener::bind(&bind_addr)
                .map(|l| Value::Handle(NativeHandle::HttpListener(HttpListenerHandle(Arc::new(l)))))
                .map_err(|e| format!("Error http_listen en '{}': {}", bind_addr, e))
        }),
        "http_listener_addr" => Some(match args.first() {
            Some(Value::Handle(NativeHandle::HttpListener(srv))) => srv
                .0
                .local_addr()
                .map(|a| Value::String(a.to_string()))
                .map_err(|e| format!("Error obteniendo dirección de listener: {}", e)),
            _ => Err("http_listener_addr espera (HttpListener)".into()),
        }),
        "http_accept_once" => Some({
            let srv = match args.first() {
                Some(Value::Handle(NativeHandle::HttpListener(s))) => s.0.clone(),
                _ => return Some(Err("http_accept_once espera (HttpListener)".into())),
            };
            let (stream, _) = match srv.accept() {
                Ok(pair) => pair,
                Err(e) => return Some(Err(format!("Error http_accept_once: {}", e))),
            };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
            let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

            let write_stream = match stream.try_clone() {
                Ok(s) => s,
                Err(e) => return Some(Err(format!("Error clonando socket HTTP: {}", e))),
            };

            let mut reader = BufReader::new(stream);
            let mut req_line = String::new();
            let _ = reader.read_line(&mut req_line);
            let mut parts = req_line.split_whitespace();
            let method = parts.next().unwrap_or("GET").to_string();
            let path = parts.next().unwrap_or("/").to_string();

            let mut content_len = 0usize;
            let mut token_hdr = String::new();
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 {
                    break;
                }
                let trimmed = line.trim_end_matches(['\r', '\n']);
                if trimmed.is_empty() {
                    break;
                }
                if let Some((k, v)) = trimmed.split_once(':') {
                    if k.eq_ignore_ascii_case("content-length") {
                        content_len = v.trim().parse::<usize>().unwrap_or(0);
                    } else if k.eq_ignore_ascii_case("x-nokyma-token") {
                        token_hdr = v.trim().to_string();
                    }
                }
            }

            if let Err(e) = limits.check_alloc(content_len, "HttpRequestBody") {
                return Some(Err(e));
            }
            let mut body_buf = vec![0u8; content_len];
            if content_len > 0 {
                let _ = reader.read_exact(&mut body_buf);
            }
            let body_str = String::from_utf8_lossy(&body_buf).to_string();

            let reply = Value::Handle(NativeHandle::HttpReply(HttpReplyHandle(Arc::new(
                Mutex::new(HttpReplyInner {
                    stream: Some(write_stream),
                }),
            ))));

            Ok(Value::Enum {
                enum_name: "HttpInbound".into(),
                variant: "HttpReq".into(),
                args: vec![
                    Value::String(method),
                    Value::String(path),
                    Value::String(token_hdr),
                    Value::String(body_str),
                    reply,
                ],
            })
        }),
        "http_respond" => Some({
            if args.len() != 3 {
                return Some(Err("http_respond espera (unique HttpReply, Int, String)".into()));
            }
            let body = match args.pop() {
                Some(Value::String(s)) => s,
                _ => return Some(Err("http_respond: body debe ser String".into())),
            };
            let status = match args.pop() {
                Some(Value::Int(code)) => code,
                _ => return Some(Err("http_respond: status debe ser Int".into())),
            };
            let reply = match args.pop() {
                Some(Value::Handle(NativeHandle::HttpReply(r))) => r,
                _ => return Some(Err("http_respond: se esperaba unique HttpReply".into())),
            };
            write_http_reply(reply, status, &body).map(|_| Value::Bool(true))
        }),
        "http_json" => Some({
            if args.len() != 3 {
                return Some(Err("http_json espera (unique HttpReply, Int, Struct | List[Struct])".into()));
            }
            let payload = args.pop().unwrap();
            let status = match args.pop() {
                Some(Value::Int(code)) => code,
                _ => return Some(Err("http_json: status debe ser Int".into())),
            };
            let reply = match args.pop() {
                Some(Value::Handle(NativeHandle::HttpReply(r))) => r,
                _ => return Some(Err("http_json: se esperaba unique HttpReply".into())),
            };
            let body = super::json::value_to_canonical_json(&payload);
            write_http_reply(reply, status, &body).map(|_| Value::Unit)
        }),
        "http_get" => Some({
            let cap = match borrow_net(args.first(), "http_get") {
                Ok(c) => c,
                Err(e) => return Some(Err(e)),
            };
            match args.get(1) {
                Some(Value::String(url)) => Ok(send_http_request(cap, "GET", url, None, None, limits)),
                _ => Err("http_get espera (NetCap, String)".into()),
            }
        }),
        "http_post_json" => Some({
            let cap = match borrow_net(args.first(), "http_post_json") {
                Ok(c) => c,
                Err(e) => return Some(Err(e)),
            };
            match (args.get(1), args.get(2), args.get(3)) {
                (
                    Some(Value::String(url)),
                    Some(Value::String(json_body)),
                    Some(Value::String(token)),
                ) => Ok(send_http_request(
                    cap,
                    "POST",
                    url,
                    Some(json_body),
                    Some(token),
                    limits,
                )),
                _ => Err("http_post_json espera (NetCap, String, String, String)".into()),
            }
        }),
        "http_put_json" => Some({
            let cap = match borrow_net(args.first(), "http_put_json") {
                Ok(c) => c,
                Err(e) => return Some(Err(e)),
            };
            match (args.get(1), args.get(2), args.get(3)) {
                (
                    Some(Value::String(url)),
                    Some(Value::String(json_body)),
                    Some(Value::String(token)),
                ) => Ok(send_http_request(
                    cap,
                    "PUT",
                    url,
                    Some(json_body),
                    Some(token),
                    limits,
                )),
                _ => Err("http_put_json espera (NetCap, String, String, String)".into()),
            }
        }),
        "http_delete" => Some({
            let cap = match borrow_net(args.first(), "http_delete") {
                Ok(c) => c,
                Err(e) => return Some(Err(e)),
            };
            match (args.get(1), args.get(2)) {
                (Some(Value::String(url)), Some(Value::String(token))) => {
                    Ok(send_http_request(cap, "DELETE", url, None, Some(token), limits))
                }
                _ => Err("http_delete espera (NetCap, String, String)".into()),
            }
        }),
        "http_request" => Some({
            let cap = match borrow_net(args.first(), "http_request") {
                Ok(c) => c,
                Err(e) => return Some(Err(e)),
            };
            match (args.get(1), args.get(2), args.get(3), args.get(4)) {
                (
                    Some(Value::String(method)),
                    Some(Value::String(url)),
                    Some(Value::String(body)),
                    Some(Value::String(token)),
                ) => {
                    let body_opt = if body.is_empty() {
                        None
                    } else {
                        Some(body.as_str())
                    };
                    Ok(send_http_request(
                        cap,
                        method,
                        url,
                        body_opt,
                        Some(token),
                        limits,
                    ))
                }
                _ => Err("http_request espera (NetCap, String, String, String, String)".into()),
            }
        }),
        _ => None,
    }
}
