use crate::runtime::vm::Value;
use std::collections::HashSet;
use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

/// Capacidad de sistema de ficheros sin autoridad ambiental (`FsCap`).
/// Confinada de forma inmutable a `root` (canónico) y al modo `read_only`.
#[derive(Clone)]
pub struct FsCapData {
    pub root: PathBuf,
    pub read_only: bool,
}

impl FsCapData {
    pub fn new_sandbox(root_dir: &str) -> Result<Self, String> {
        if root_dir.trim().is_empty() {
            return Err("fs_sandbox: la ruta raíz no puede estar vacía".into());
        }
        fs::create_dir_all(root_dir)
            .map_err(|e| format!("fs_sandbox: no se pudo preparar '{}': {}", root_dir, e))?;
        let canonical = fs::canonicalize(root_dir)
            .map_err(|e| format!("fs_sandbox: no se pudo canonicalizar '{}': {}", root_dir, e))?;
        Ok(Self {
            root: canonical,
            read_only: false,
        })
    }

    /// Resuelve una ruta relativa verificando ausencia de `..`, rutas absolutas y escapes por symlink.
    pub fn resolve_confined(&self, rel_path: &str, create_parents: bool) -> Result<PathBuf, String> {
        if rel_path.is_empty() || rel_path.contains('\0') {
            return Err("Violación FsCap: ruta vacía o con bytes nulos".into());
        }
        let rel = Path::new(rel_path);
        if rel.is_absolute() {
            return Err(format!(
                "Violación FsCap: se rechazó la ruta absoluta '{}'",
                rel_path
            ));
        }

        let mut candidate = self.root.clone();
        for comp in rel.components() {
            match comp {
                Component::Normal(part) => candidate.push(part),
                Component::CurDir => {}
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                    return Err(format!(
                        "Violación FsCap: intento de escape de directorio ('..') en '{}'",
                        rel_path
                    ));
                }
            }
        }

        if let Some(parent) = candidate.parent() {
            if create_parents && !self.read_only {
                fs::create_dir_all(parent).map_err(|e| {
                    format!("Error FsCap creando directorio padre: {}", e)
                })?;
            }
            if parent.exists() {
                let canon_parent = fs::canonicalize(parent)
                    .map_err(|e| format!("Error FsCap verificando padre: {}", e))?;
                if !canon_parent.starts_with(&self.root) {
                    return Err(format!(
                        "Violación FsCap: escape por enlace simbólico detectado en '{}'",
                        rel_path
                    ));
                }
            }
        }

        if candidate.exists() {
            let canon_target = fs::canonicalize(&candidate)
                .map_err(|e| format!("Error FsCap verificando destino: {}", e))?;
            if !canon_target.starts_with(&self.root) {
                return Err(format!(
                    "Violación FsCap: el archivo destino '{}' apunta fuera del sandbox",
                    rel_path
                ));
            }
        }

        Ok(candidate)
    }
}

/// Capacidad de red sin autoridad ambiental (`NetCap`).
/// Solo autoriza conexiones a los endpoints `host:port` listados explícitamente.
#[derive(Clone)]
pub struct NetCapData {
    pub allowed_endpoints: HashSet<String>,
}

impl NetCapData {
    pub fn allows(&self, endpoint: &str) -> bool {
        let normalized = endpoint.trim().to_ascii_lowercase();
        if self.allowed_endpoints.contains(&normalized) {
            return true;
        }
        if let Some((host, _port)) = normalized.rsplit_once(':') {
            let wildcard = format!("{}:*", host);
            if self.allowed_endpoints.contains(&wildcard) {
                return true;
            }
        }
        false
    }
}

/// Capacidad de entorno sin autoridad ambiental (`EnvCap`).
/// Solo permite leer las variables de entorno listadas explícitamente (anti-exfiltración de secretos).
#[derive(Clone)]
pub struct EnvCapData {
    pub allowed_keys: HashSet<String>,
}

/// Contenedor extensible de capacidades y recursos nativos compartidos de forma segura entre hilos.
#[derive(Clone)]
pub enum NativeHandle {
    FsCap(Arc<FsCapData>),
    NetCap(Arc<NetCapData>),
    EnvCap(Arc<EnvCapData>),
    ConfigCap(Arc<super::config::ConfigCapData>),
    JsonDoc(Arc<super::json::JsonVal>),
    Matrix(super::tensor::MatrixData),
    KvStore(super::kv_tx::KvStoreHandle),
    KvTx(super::kv_tx::KvTxHandle),
    HttpListener(super::http::HttpListenerHandle),
    HttpReply(super::http::HttpReplyHandle),
    QueueCap(super::queue::QueueCapHandle),
    QueueMsg(super::queue::QueueMsgHandle),
    SftpCap(Arc<super::protocols::SftpCapData>),
    EmailCap(super::protocols::EmailCapHandle),
    PgCap(Arc<super::postgres::PgCapData>),
    PgTx(super::postgres::PgTxHandle),
    MongoCap(Arc<super::mongodb::MongoCapData>),
}

impl fmt::Debug for NativeHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NativeHandle::FsCap(c) => write!(
                f,
                "FsCap(root={:?}, ro={})",
                c.root.display(),
                c.read_only
            ),
            NativeHandle::NetCap(c) => {
                write!(f, "NetCap({} endpoints)", c.allowed_endpoints.len())
            }
            NativeHandle::EnvCap(c) => write!(f, "EnvCap({} keys)", c.allowed_keys.len()),
            NativeHandle::ConfigCap(c) => write!(f, "ConfigCap(stage={})", c.stage),
            NativeHandle::JsonDoc(_) => write!(f, "JsonDoc(<parsed>)"),
            NativeHandle::Matrix(m) => write!(f, "Matrix({}x{})", m.rows, m.cols),
            NativeHandle::KvStore(_) => write!(f, "KvStore(<open>)"),
            NativeHandle::KvTx(_) => write!(f, "KvTx(<active>)"),
            NativeHandle::HttpListener(_) => write!(f, "HttpListener(<bound>)"),
            NativeHandle::HttpReply(_) => write!(f, "HttpReply(<pending>)"),
            NativeHandle::QueueCap(_) => write!(f, "QueueCap(<open>)"),
            NativeHandle::QueueMsg(_) => write!(f, "QueueMsg(<leased>)"),
            NativeHandle::SftpCap(s) => write!(f, "SftpCap({})", s.endpoint),
            NativeHandle::EmailCap(e) => write!(f, "EmailCap({})", e.0.smtp_endpoint),
            NativeHandle::PgCap(p) => write!(f, "PgCap({}/{})", p.endpoint, p.database),
            NativeHandle::PgTx(_) => write!(f, "PgTx(<active>)"),
            NativeHandle::MongoCap(m) => write!(f, "MongoCap({}/{})", m.endpoint, m.database),
        }
    }
}

pub fn try_call_caps(func_name: &str, args: &[Value]) -> Option<Result<Value, String>> {
    match func_name {
        "fs_sandbox" => Some(match args.first() {
            Some(Value::String(root)) => FsCapData::new_sandbox(root)
                .map(|cap| Value::Handle(NativeHandle::FsCap(Arc::new(cap)))),
            _ => Err("fs_sandbox espera (String)".into()),
        }),
        "fs_narrow" => Some(match (args.first(), args.get(1)) {
            (Some(Value::Handle(NativeHandle::FsCap(cap))), Some(Value::String(subdir))) => {
                match cap.resolve_confined(subdir, !cap.read_only) {
                    Ok(sub_path) => {
                        if !sub_path.exists() {
                            if cap.read_only {
                                return Some(Err(format!(
                                    "Violación FsCap: subdirectorio '{}' no existe en capacidad de solo lectura",
                                    subdir
                                )));
                            }
                            if let Err(e) = fs::create_dir_all(&sub_path) {
                                return Some(Err(format!(
                                    "Error creando sub-sandbox '{}': {}",
                                    subdir, e
                                )));
                            }
                        }
                        match fs::canonicalize(&sub_path) {
                            Ok(canon) if canon.starts_with(&cap.root) => {
                                Ok(Value::Handle(NativeHandle::FsCap(Arc::new(FsCapData {
                                    root: canon,
                                    read_only: cap.read_only,
                                }))))
                            }
                            _ => Err("Violación FsCap: sub-sandbox fuera de la raíz permitida".into()),
                        }
                    }
                    Err(e) => Err(e),
                }
            }
            _ => Err("fs_narrow espera (FsCap, String)".into()),
        }),
        "fs_readonly" => Some(match args.first() {
            Some(Value::Handle(NativeHandle::FsCap(cap))) => {
                Ok(Value::Handle(NativeHandle::FsCap(Arc::new(FsCapData {
                    root: cap.root.clone(),
                    read_only: true,
                }))))
            }
            _ => Err("fs_readonly espera (FsCap)".into()),
        }),
        "fs_is_readonly" => Some(match args.first() {
            Some(Value::Handle(NativeHandle::FsCap(cap))) => Ok(Value::Bool(cap.read_only)),
            _ => Err("fs_is_readonly espera (FsCap)".into()),
        }),
        "net_sandbox" => Some(match args.first() {
            Some(Value::List(items)) => {
                let mut set = HashSet::with_capacity(items.len());
                for item in items {
                    match item {
                        Value::String(ep) if !ep.trim().is_empty() => {
                            set.insert(ep.trim().to_ascii_lowercase());
                        }
                        _ => {
                            return Some(Err(
                                "net_sandbox: cada endpoint permitido debe ser un String no vacío"
                                    .into(),
                            ))
                        }
                    }
                }
                Ok(Value::Handle(NativeHandle::NetCap(Arc::new(NetCapData {
                    allowed_endpoints: set,
                }))))
            }
            _ => Err("net_sandbox espera (List[String])".into()),
        }),
        "net_narrow" => Some(match (args.first(), args.get(1)) {
            (Some(Value::Handle(NativeHandle::NetCap(parent))), Some(Value::List(subset))) => {
                let mut narrowed = HashSet::with_capacity(subset.len());
                for item in subset {
                    if let Value::String(ep) = item {
                        let norm = ep.trim().to_ascii_lowercase();
                        if !parent.allows(&norm) {
                            return Some(Err(format!(
                                "Violación NetCap: intento de escalada de privilegios hacia endpoint no autorizado '{}'",
                                ep
                            )));
                        }
                        narrowed.insert(norm);
                    } else {
                        return Some(Err("net_narrow espera List[String]".into()));
                    }
                }
                Ok(Value::Handle(NativeHandle::NetCap(Arc::new(NetCapData {
                    allowed_endpoints: narrowed,
                }))))
            }
            _ => Err("net_narrow espera (NetCap, List[String])".into()),
        }),
        "net_allows" => Some(match (args.first(), args.get(1)) {
            (Some(Value::Handle(NativeHandle::NetCap(cap))), Some(Value::String(ep))) => {
                Ok(Value::Bool(cap.allows(ep)))
            }
            _ => Err("net_allows espera (NetCap, String)".into()),
        }),
        "env_sandbox" => Some(match args.first() {
            Some(Value::List(items)) => {
                let mut keys = HashSet::with_capacity(items.len());
                for item in items {
                    match item {
                        Value::String(k) if !k.trim().is_empty() => {
                            keys.insert(k.trim().to_string());
                        }
                        _ => {
                            return Some(Err(
                                "env_sandbox: cada nombre de variable debe ser un String no vacío"
                                    .into(),
                            ))
                        }
                    }
                }
                Ok(Value::Handle(NativeHandle::EnvCap(Arc::new(EnvCapData {
                    allowed_keys: keys,
                }))))
            }
            _ => Err("env_sandbox espera (List[String])".into()),
        }),
        "env_get_or" => Some(match (args.first(), args.get(1), args.get(2)) {
            (
                Some(Value::Handle(NativeHandle::EnvCap(cap))),
                Some(Value::String(key)),
                Some(Value::String(fallback)),
            ) => {
                if !cap.allowed_keys.contains(key) {
                    return Some(Err(format!(
                        "Violación EnvCap: lectura de variable de entorno '{}' no autorizada",
                        key
                    )));
                }
                let val = std::env::var(key)
                    .ok()
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| fallback.clone());
                Ok(Value::String(val))
            }
            _ => Err("env_get_or espera (EnvCap, String, String)".into()),
        }),
        _ => None,
    }
}
