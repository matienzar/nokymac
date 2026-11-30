use super::caps::{FsCapData, NativeHandle, NetCapData};
use super::crypto::{bytes_to_hex, constant_time_eq_bytes, sha256_bytes};
use crate::runtime::vm::{Value, VmLimits};
use std::collections::HashSet;
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// Capacidad SFTP confinada a un endpoint autorizado y directorio de transferencia verificado con SHA-256.
#[derive(Clone)]
pub struct SftpCapData {
    pub endpoint: String,
    pub storage: Arc<FsCapData>,
}

/// Capacidad Email/SMTP anti-exfiltración: restringe servidor, dominios destinatarios y cabeceras CRLF.
pub struct EmailCapData {
    pub smtp_endpoint: String,
    pub allowed_domains: HashSet<String>,
    pub spool: Arc<FsCapData>,
    pub sent_count: AtomicUsize,
}

#[derive(Clone)]
pub struct EmailCapHandle(pub Arc<EmailCapData>);

fn borrow_net<'a>(val: Option<&'a Value>, fn_name: &str) -> Result<&'a NetCapData, String> {
    match val {
        Some(Value::Handle(NativeHandle::NetCap(c))) => Ok(c.as_ref()),
        _ => Err(format!("{}: se esperaba NetCap", fn_name)),
    }
}

fn borrow_fs_arc<'a>(val: Option<&'a Value>, fn_name: &str) -> Result<&'a Arc<FsCapData>, String> {
    match val {
        Some(Value::Handle(NativeHandle::FsCap(c))) => Ok(c),
        _ => Err(format!("{}: se esperaba FsCap", fn_name)),
    }
}

pub fn try_call_protocols(
    func_name: &str,
    args: &[Value],
    limits: &VmLimits,
) -> Option<Result<Value, String>> {
    match func_name {
        "sftp_connect" => Some({
            let net = match borrow_net(args.first(), "sftp_connect") {
                Ok(n) => n,
                Err(e) => return Some(Err(e)),
            };
            let endpoint = match args.get(1) {
                Some(Value::String(ep)) => ep.clone(),
                _ => return Some(Err("sftp_connect espera (NetCap, String, FsCap)".into())),
            };
            if !net.allows(&endpoint) {
                return Some(Err(format!(
                    "Violación NetCap en sftp_connect: endpoint '{}' no autorizado",
                    endpoint
                )));
            }
            let fs_cap = match borrow_fs_arc(args.get(2), "sftp_connect") {
                Ok(f) => Arc::clone(f),
                Err(e) => return Some(Err(e)),
            };
            Ok(Value::Handle(NativeHandle::SftpCap(Arc::new(
                SftpCapData {
                    endpoint,
                    storage: fs_cap,
                },
            ))))
        }),
        "sftp_put" => Some(match (args.first(), args.get(1), args.get(2)) {
            (
                Some(Value::Handle(NativeHandle::SftpCap(sftp))),
                Some(Value::String(remote_path)),
                Some(Value::String(content)),
            ) => {
                if sftp.storage.read_only {
                    return Some(Err("Violación SftpCap: almacenamiento en modo solo lectura".into()));
                }
                if let Err(e) = limits.check_alloc(content.len(), "SftpUpload") {
                    return Some(Err(e));
                }
                match sftp.storage.resolve_confined(remote_path, true) {
                    Ok(target) => {
                        let sum_path = PathWithExt::sha256_sidecar(&target);
                        let digest = bytes_to_hex(&sha256_bytes(content.as_bytes()));
                        if let Err(e) = fs::write(&target, content.as_bytes()) {
                            return Some(Err(format!("Error sftp_put escribiendo payload: {}", e)));
                        }
                        if let Err(e) = fs::write(&sum_path, digest.as_bytes()) {
                            return Some(Err(format!("Error sftp_put escribiendo checksum: {}", e)));
                        }
                        Ok(Value::Bool(true))
                    }
                    Err(e) => Err(e),
                }
            }
            _ => Err("sftp_put espera (SftpCap, String, String)".into()),
        }),
        "sftp_get" => Some(match (args.first(), args.get(1)) {
            (
                Some(Value::Handle(NativeHandle::SftpCap(sftp))),
                Some(Value::String(remote_path)),
            ) => match sftp.storage.resolve_confined(remote_path, false) {
                Ok(target) => {
                    let content = match fs::read_to_string(&target) {
                        Ok(c) => c,
                        Err(e) => return Some(Err(format!("Error sftp_get leyendo '{}': {}", remote_path, e))),
                    };
                    if let Err(e) = limits.check_alloc(content.len(), "SftpDownload") {
                        return Some(Err(e));
                    }
                    let sum_path = PathWithExt::sha256_sidecar(&target);
                    let expected_hex = match fs::read_to_string(&sum_path) {
                        Ok(h) => h,
                        Err(_) => {
                            return Some(Err(format!(
                                "Violación de integridad SFTP: falta firma SHA-256 para '{}'",
                                remote_path
                            )))
                        }
                    };
                    let actual_hex = bytes_to_hex(&sha256_bytes(content.as_bytes()));
                    if !constant_time_eq_bytes(expected_hex.trim().as_bytes(), actual_hex.as_bytes())
                    {
                        return Some(Err(format!(
                            "Violación de integridad SFTP: el archivo '{}' fue alterado en tránsito/disco",
                            remote_path
                        )));
                    }
                    Ok(Value::String(content))
                }
                Err(e) => Err(e),
            },
            _ => Err("sftp_get espera (SftpCap, String)".into()),
        }),
        "sftp_list" => Some(match (args.first(), args.get(1)) {
            (Some(Value::Handle(NativeHandle::SftpCap(sftp))), Some(Value::String(rel_dir))) => {
                let target = if rel_dir == "." || rel_dir.is_empty() {
                    sftp.storage.root.clone()
                } else {
                    match sftp.storage.resolve_confined(rel_dir, false) {
                        Ok(t) => t,
                        Err(e) => return Some(Err(e)),
                    }
                };
                let rd = match fs::read_dir(&target) {
                    Ok(r) => r,
                    Err(e) => return Some(Err(format!("Error sftp_list: {}", e))),
                };
                let mut files: Vec<String> = rd
                    .flatten()
                    .filter_map(|e| e.file_name().to_str().map(|s| s.to_string()))
                    .filter(|name| !name.ends_with(".sha256") && !name.starts_with(".nk_tmp_"))
                    .collect();
                files.sort();
                Ok(Value::List(files.into_iter().map(Value::String).collect()))
            }
            _ => Err("sftp_list espera (SftpCap, String)".into()),
        }),
        "email_sandbox" => Some({
            let net = match borrow_net(args.first(), "email_sandbox") {
                Ok(n) => n,
                Err(e) => return Some(Err(e)),
            };
            let smtp_ep = match args.get(1) {
                Some(Value::String(s)) => s.clone(),
                _ => {
                    return Some(Err(
                        "email_sandbox espera (NetCap, String, List[String], FsCap)".into(),
                    ))
                }
            };
            if !net.allows(&smtp_ep) {
                return Some(Err(format!(
                    "Violación NetCap en email_sandbox: servidor SMTP '{}' no autorizado",
                    smtp_ep
                )));
            }
            let domains = match args.get(2) {
                Some(Value::List(items)) => {
                    let mut set = HashSet::new();
                    for item in items {
                        match item {
                            Value::String(d) if !d.trim().is_empty() => {
                                set.insert(d.trim().to_ascii_lowercase());
                            }
                            _ => {
                                return Some(Err(
                                    "email_sandbox: dominios permitidos deben ser String no vacíos"
                                        .into(),
                                ))
                            }
                        }
                    }
                    set
                }
                _ => return Some(Err("email_sandbox espera List[String] en arg 3".into())),
            };
            let spool = match borrow_fs_arc(args.get(3), "email_sandbox") {
                Ok(f) => Arc::clone(f),
                Err(e) => return Some(Err(e)),
            };
            if spool.read_only {
                return Some(Err("email_sandbox requiere un FsCap de escritura para spool".into()));
            }
            Ok(Value::Handle(NativeHandle::EmailCap(EmailCapHandle(
                Arc::new(EmailCapData {
                    smtp_endpoint: smtp_ep,
                    allowed_domains: domains,
                    spool,
                    sent_count: AtomicUsize::new(0),
                }),
            ))))
        }),
        "email_send" => Some(match (args.first(), args.get(1), args.get(2), args.get(3)) {
            (
                Some(Value::Handle(NativeHandle::EmailCap(cap))),
                Some(Value::String(to_addr)),
                Some(Value::String(subject)),
                Some(Value::String(body)),
            ) => {
                if to_addr.contains(['\r', '\n']) || subject.contains(['\r', '\n']) {
                    return Some(Err(
                        "Violación EmailCap: inyección de cabeceras CRLF bloqueada".into(),
                    ));
                }
                let (_, domain) = match to_addr.split_once('@') {
                    Some((local, dom)) if !local.is_empty() && !dom.is_empty() => (local, dom),
                    _ => {
                        return Some(Err(format!(
                            "Dirección de correo inválida: '{}'",
                            to_addr
                        )))
                    }
                };
                if !cap.0.allowed_domains.contains(&domain.to_ascii_lowercase()) {
                    return Some(Err(format!(
                        "Violación EmailCap (anti-exfiltración): dominio destinatario '{}' no autorizado",
                        domain
                    )));
                }
                let idx = cap.0.sent_count.fetch_add(1, Ordering::SeqCst) + 1;
                let eml_name = format!("msg_{:04}.eml", idx);
                let target = match cap.0.spool.resolve_confined(&eml_name, true) {
                    Ok(t) => t,
                    Err(e) => return Some(Err(e)),
                };
                let rfc5322 = format!(
                    "X-SMTP-Endpoint: {}\r\nTo: {}\r\nSubject: {}\r\nContent-SHA256: {}\r\n\r\n{}",
                    cap.0.smtp_endpoint,
                    to_addr,
                    subject,
                    bytes_to_hex(&sha256_bytes(body.as_bytes())),
                    body
                );
                fs::write(&target, rfc5322.as_bytes())
                    .map(|_| Value::Bool(true))
                    .map_err(|e| format!("Error guardando correo en spool: {}", e))
            }
            _ => Err("email_send espera (EmailCap, String, String, String)".into()),
        }),
        "email_sent_count" => Some(match args.first() {
            Some(Value::Handle(NativeHandle::EmailCap(cap))) => {
                Ok(Value::Int(cap.0.sent_count.load(Ordering::SeqCst) as i64))
            }
            _ => Err("email_sent_count espera (EmailCap)".into()),
        }),
        _ => None,
    }
}

struct PathWithExt;
impl PathWithExt {
    fn sha256_sidecar(path: &std::path::Path) -> std::path::PathBuf {
        let mut os = path.as_os_str().to_os_string();
        os.push(".sha256");
        std::path::PathBuf::from(os)
    }
}
