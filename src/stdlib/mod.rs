pub mod caps;
pub mod core;
pub mod crypto;
pub mod fs;
pub mod http;
pub mod json;
pub mod kv_tx;
pub mod protocols;
pub mod queue;
pub mod security;
pub mod tensor;

use crate::frontend::ast::{LinearQualifier, TypeExpr, Variant};
use crate::runtime::vm::{MemoryStats, Value, VmLimits};

/// Firma estática para funciones nativas de tipos fijos en `src/stdlib/`.
#[derive(Debug, Clone)]
pub struct StdlibSignature {
    pub name: &'static str,
    pub params: Vec<TypeExpr>,
    pub return_type: TypeExpr,
}

pub fn t_simple(name: &str) -> TypeExpr {
    TypeExpr::Simple {
        qualifier: None,
        name: name.into(),
        generics: vec![],
    }
}

pub fn t_unique(name: &str) -> TypeExpr {
    TypeExpr::Simple {
        qualifier: Some(LinearQualifier::Unique),
        name: name.into(),
        generics: vec![],
    }
}

pub fn t_borrow(name: &str) -> TypeExpr {
    TypeExpr::Simple {
        qualifier: Some(LinearQualifier::Borrow),
        name: name.into(),
        generics: vec![],
    }
}

pub fn t_list(inner: TypeExpr) -> TypeExpr {
    TypeExpr::Simple {
        qualifier: None,
        name: "List".into(),
        generics: vec![inner],
    }
}

/// Tipos nativos opacos (capacidades y recursos) reconocidos estáticamente por el compilador.
pub fn builtin_opaque_types() -> &'static [&'static str] {
    &[
        "FsCap",
        "NetCap",
        "Matrix",
        "KvStore",
        "KvTx",
        "HttpListener",
        "HttpReply",
        "QueueCap",
        "QueueMsg",
        "SftpCap",
        "EmailCap",
    ]
}

/// Tipos suma (ADTs) predeclarados en la plataforma Nokyma para manejo seguro sin excepciones.
pub fn builtin_enums() -> Vec<(&'static str, Vec<Variant>)> {
    vec![
        (
            "EnvelopeResult",
            vec![
                Variant {
                    name: "Verified".into(),
                    parameters: vec![t_simple("String"), t_simple("Int"), t_simple("String")],
                },
                Variant {
                    name: "Rejected".into(),
                    parameters: vec![t_simple("String")],
                },
            ],
        ),
        (
            "HttpResult",
            vec![
                Variant {
                    name: "HttpOk".into(),
                    parameters: vec![t_simple("Int"), t_simple("String")],
                },
                Variant {
                    name: "HttpErr".into(),
                    parameters: vec![t_simple("String")],
                },
            ],
        ),
        (
            "HttpInbound",
            vec![Variant {
                name: "HttpReq".into(),
                parameters: vec![
                    t_simple("String"),
                    t_simple("String"),
                    t_simple("String"),
                    t_simple("String"),
                    t_unique("HttpReply"),
                ],
            }],
        ),
        (
            "QueueLease",
            vec![
                Variant {
                    name: "QueueItem".into(),
                    parameters: vec![t_unique("QueueMsg")],
                },
                Variant {
                    name: "QueueEmpty".into(),
                    parameters: vec![],
                },
            ],
        ),
    ]
}

/// Lista de identificadores reservados en el entorno base para funciones stdlib polimórficas y fijas.
pub fn all_builtin_names() -> Vec<&'static str> {
    let mut names = vec![
        "print",
        "to_string",
        "json_stringify",
        "to_int",
        "to_float",
        "channel",
        "send",
        "recv",
    ];
    for sig in fixed_signatures() {
        names.push(sig.name);
    }
    names
}

/// Firmas estáticas exactas de las primitivas de stdlib.
pub fn fixed_signatures() -> Vec<StdlibSignature> {
    vec![
        // Tensores legacy (v1.0)
        StdlibSignature {
            name: "normalize",
            params: vec![t_unique("Tensor")],
            return_type: t_unique("Tensor"),
        },
        StdlibSignature {
            name: "compute",
            params: vec![t_unique("Tensor"), t_simple("Int")],
            return_type: t_unique("Tensor"),
        },
        StdlibSignature {
            name: "calculate_metrics",
            params: vec![t_borrow("Tensor")],
            return_type: t_simple("Unit"),
        },
        // Capacidades sin autoridad ambiental (Hito 2.2)
        StdlibSignature {
            name: "fs_sandbox",
            params: vec![t_simple("String")],
            return_type: t_simple("FsCap"),
        },
        StdlibSignature {
            name: "fs_narrow",
            params: vec![t_borrow("FsCap"), t_simple("String")],
            return_type: t_simple("FsCap"),
        },
        StdlibSignature {
            name: "fs_readonly",
            params: vec![t_borrow("FsCap")],
            return_type: t_simple("FsCap"),
        },
        StdlibSignature {
            name: "fs_is_readonly",
            params: vec![t_borrow("FsCap")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "net_sandbox",
            params: vec![t_list(t_simple("String"))],
            return_type: t_simple("NetCap"),
        },
        StdlibSignature {
            name: "net_narrow",
            params: vec![t_borrow("NetCap"), t_list(t_simple("String"))],
            return_type: t_simple("NetCap"),
        },
        StdlibSignature {
            name: "net_allows",
            params: vec![t_borrow("NetCap"), t_simple("String")],
            return_type: t_simple("Bool"),
        },
        // Criptografía e integridad entre agentes (Hito 2.2)
        StdlibSignature {
            name: "sha256",
            params: vec![t_simple("String")],
            return_type: t_simple("String"),
        },
        StdlibSignature {
            name: "hmac_sha256",
            params: vec![t_simple("String"), t_simple("String")],
            return_type: t_simple("String"),
        },
        StdlibSignature {
            name: "constant_time_eq",
            params: vec![t_simple("String"), t_simple("String")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "seal_envelope",
            params: vec![
                t_simple("String"),
                t_simple("String"),
                t_simple("Int"),
                t_simple("String"),
            ],
            return_type: t_simple("String"),
        },
        StdlibSignature {
            name: "verify_envelope",
            params: vec![t_simple("String"), t_simple("String"), t_simple("Int")],
            return_type: t_simple("EnvelopeResult"),
        },
        // Motor Matricial 2D Contiguo + Perceus In-Place (Hito 2.3)
        StdlibSignature {
            name: "matrix_zeros",
            params: vec![t_simple("Int"), t_simple("Int")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_fill",
            params: vec![t_simple("Int"), t_simple("Int"), t_simple("Float")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_identity",
            params: vec![t_simple("Int")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_from_list",
            params: vec![t_simple("Int"), t_simple("Int"), t_list(t_simple("Float"))],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_to_list",
            params: vec![t_borrow("Matrix")],
            return_type: t_list(t_simple("Float")),
        },
        StdlibSignature {
            name: "matrix_rows",
            params: vec![t_borrow("Matrix")],
            return_type: t_simple("Int"),
        },
        StdlibSignature {
            name: "matrix_cols",
            params: vec![t_borrow("Matrix")],
            return_type: t_simple("Int"),
        },
        StdlibSignature {
            name: "matrix_get",
            params: vec![t_borrow("Matrix"), t_simple("Int"), t_simple("Int")],
            return_type: t_simple("Float"),
        },
        StdlibSignature {
            name: "matrix_set",
            params: vec![
                t_unique("Matrix"),
                t_simple("Int"),
                t_simple("Int"),
                t_simple("Float"),
            ],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_scale",
            params: vec![t_unique("Matrix"), t_simple("Float")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_relu",
            params: vec![t_unique("Matrix")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_add",
            params: vec![t_unique("Matrix"), t_borrow("Matrix")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_sub",
            params: vec![t_unique("Matrix"), t_borrow("Matrix")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_hadamard",
            params: vec![t_unique("Matrix"), t_borrow("Matrix")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_matmul",
            params: vec![t_borrow("Matrix"), t_borrow("Matrix")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_transpose",
            params: vec![t_borrow("Matrix")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_sum",
            params: vec![t_borrow("Matrix")],
            return_type: t_simple("Float"),
        },
        StdlibSignature {
            name: "matrix_dot",
            params: vec![t_borrow("Matrix"), t_borrow("Matrix")],
            return_type: t_simple("Float"),
        },
        // Ficheros Sandboxed con FsCap (Hito 2.4)
        StdlibSignature {
            name: "fs_write_text",
            params: vec![t_borrow("FsCap"), t_simple("String"), t_simple("String")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "fs_append_text",
            params: vec![t_borrow("FsCap"), t_simple("String"), t_simple("String")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "fs_read_text",
            params: vec![t_borrow("FsCap"), t_simple("String")],
            return_type: t_simple("String"),
        },
        StdlibSignature {
            name: "fs_exists",
            params: vec![t_borrow("FsCap"), t_simple("String")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "fs_delete",
            params: vec![t_borrow("FsCap"), t_simple("String")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "fs_list_dir",
            params: vec![t_borrow("FsCap"), t_simple("String")],
            return_type: t_list(t_simple("String")),
        },
        // JSON Canónico Determinista (Hito 2.4)
        StdlibSignature {
            name: "json_valid",
            params: vec![t_simple("String")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "json_canonicalize",
            params: vec![t_simple("String")],
            return_type: t_simple("String"),
        },
        StdlibSignature {
            name: "json_has_key",
            params: vec![t_simple("String"), t_simple("String")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "json_get_str",
            params: vec![t_simple("String"), t_simple("String")],
            return_type: t_simple("String"),
        },
        StdlibSignature {
            name: "json_get_int",
            params: vec![t_simple("String"), t_simple("String")],
            return_type: t_simple("Int"),
        },
        StdlibSignature {
            name: "json_get_float",
            params: vec![t_simple("String"), t_simple("String")],
            return_type: t_simple("Float"),
        },
        StdlibSignature {
            name: "json_get_bool",
            params: vec![t_simple("String"), t_simple("String")],
            return_type: t_simple("Bool"),
        },
        // Transacciones Lineales con Rollback Automático en Drop (Hito 2.4)
        StdlibSignature {
            name: "kv_open",
            params: vec![],
            return_type: t_simple("KvStore"),
        },
        StdlibSignature {
            name: "kv_get",
            params: vec![t_borrow("KvStore"), t_simple("String")],
            return_type: t_simple("String"),
        },
        StdlibSignature {
            name: "kv_has",
            params: vec![t_borrow("KvStore"), t_simple("String")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "kv_len",
            params: vec![t_borrow("KvStore")],
            return_type: t_simple("Int"),
        },
        StdlibSignature {
            name: "kv_commit_count",
            params: vec![t_borrow("KvStore")],
            return_type: t_simple("Int"),
        },
        StdlibSignature {
            name: "kv_rollback_count",
            params: vec![t_borrow("KvStore")],
            return_type: t_simple("Int"),
        },
        StdlibSignature {
            name: "kv_begin",
            params: vec![t_borrow("KvStore")],
            return_type: t_unique("KvTx"),
        },
        StdlibSignature {
            name: "kv_tx_put",
            params: vec![t_unique("KvTx"), t_simple("String"), t_simple("String")],
            return_type: t_unique("KvTx"),
        },
        StdlibSignature {
            name: "kv_tx_delete",
            params: vec![t_unique("KvTx"), t_simple("String")],
            return_type: t_unique("KvTx"),
        },
        StdlibSignature {
            name: "kv_commit",
            params: vec![t_unique("KvTx")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "kv_rollback",
            params: vec![t_unique("KvTx")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "kv_save_snapshot",
            params: vec![t_borrow("KvStore"), t_borrow("FsCap"), t_simple("String")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "kv_load_snapshot",
            params: vec![t_borrow("FsCap"), t_simple("String")],
            return_type: t_simple("KvStore"),
        },
        // HTTP/1.1 Cliente y Servidor sobre Sockets Reales con NetCap (Hito 2.5)
        StdlibSignature {
            name: "http_listen",
            params: vec![t_borrow("NetCap"), t_simple("String")],
            return_type: t_simple("HttpListener"),
        },
        StdlibSignature {
            name: "http_listener_addr",
            params: vec![t_borrow("HttpListener")],
            return_type: t_simple("String"),
        },
        StdlibSignature {
            name: "http_accept_once",
            params: vec![t_borrow("HttpListener")],
            return_type: t_simple("HttpInbound"),
        },
        StdlibSignature {
            name: "http_respond",
            params: vec![t_unique("HttpReply"), t_simple("Int"), t_simple("String")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "http_get",
            params: vec![t_borrow("NetCap"), t_simple("String")],
            return_type: t_simple("HttpResult"),
        },
        StdlibSignature {
            name: "http_post_json",
            params: vec![
                t_borrow("NetCap"),
                t_simple("String"),
                t_simple("String"),
                t_simple("String"),
            ],
            return_type: t_simple("HttpResult"),
        },
        // Colas Multi-Agente con Ack/Nack en Drop + Dead-Letter Queue (Hito 2.5)
        StdlibSignature {
            name: "queue_open",
            params: vec![t_simple("Int")],
            return_type: t_simple("QueueCap"),
        },
        StdlibSignature {
            name: "queue_push",
            params: vec![t_borrow("QueueCap"), t_simple("String")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "queue_lease",
            params: vec![t_borrow("QueueCap")],
            return_type: t_simple("QueueLease"),
        },
        StdlibSignature {
            name: "queue_msg_body",
            params: vec![t_borrow("QueueMsg")],
            return_type: t_simple("String"),
        },
        StdlibSignature {
            name: "queue_msg_attempts",
            params: vec![t_borrow("QueueMsg")],
            return_type: t_simple("Int"),
        },
        StdlibSignature {
            name: "queue_ack",
            params: vec![t_unique("QueueMsg")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "queue_nack",
            params: vec![t_unique("QueueMsg")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "queue_len",
            params: vec![t_borrow("QueueCap")],
            return_type: t_simple("Int"),
        },
        StdlibSignature {
            name: "queue_dlq_len",
            params: vec![t_borrow("QueueCap")],
            return_type: t_simple("Int"),
        },
        StdlibSignature {
            name: "queue_acked_count",
            params: vec![t_borrow("QueueCap")],
            return_type: t_simple("Int"),
        },
        StdlibSignature {
            name: "queue_requeued_count",
            params: vec![t_borrow("QueueCap")],
            return_type: t_simple("Int"),
        },
        // Protocolos SFTP (con SHA-256 sidecar) y Email Anti-Exfiltración (Hito 2.5)
        StdlibSignature {
            name: "sftp_connect",
            params: vec![t_borrow("NetCap"), t_simple("String"), t_borrow("FsCap")],
            return_type: t_simple("SftpCap"),
        },
        StdlibSignature {
            name: "sftp_put",
            params: vec![t_borrow("SftpCap"), t_simple("String"), t_simple("String")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "sftp_get",
            params: vec![t_borrow("SftpCap"), t_simple("String")],
            return_type: t_simple("String"),
        },
        StdlibSignature {
            name: "sftp_list",
            params: vec![t_borrow("SftpCap"), t_simple("String")],
            return_type: t_list(t_simple("String")),
        },
        StdlibSignature {
            name: "email_sandbox",
            params: vec![
                t_borrow("NetCap"),
                t_simple("String"),
                t_list(t_simple("String")),
                t_borrow("FsCap"),
            ],
            return_type: t_simple("EmailCap"),
        },
        StdlibSignature {
            name: "email_send",
            params: vec![
                t_borrow("EmailCap"),
                t_simple("String"),
                t_simple("String"),
                t_simple("String"),
            ],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "email_sent_count",
            params: vec![t_borrow("EmailCap")],
            return_type: t_simple("Int"),
        },
    ]
}

/// Despachador central de llamadas nativas compartido por `BytecodeVm` y `VirtualMachine` (IR).
/// Recibe `eval_args` por valor para preservar `Arc::strong_count == 1` en movimientos Perceus.
pub fn call_stdlib(
    func_name: &str,
    eval_args: Vec<Value>,
    stats: &mut MemoryStats,
    limits: &VmLimits,
) -> Result<Value, String> {
    if let Some(res) = core::try_call(func_name, &eval_args) {
        return res;
    }
    if let Some(res) = caps::try_call_caps(func_name, &eval_args) {
        return res;
    }
    if let Some(res) = security::try_call_security(func_name, &eval_args) {
        return res;
    }
    if let Some(res) = fs::try_call_fs(func_name, &eval_args, limits) {
        return res;
    }
    if let Some(res) = json::try_call_json(func_name, &eval_args) {
        return res;
    }
    if let Some(res) = protocols::try_call_protocols(func_name, &eval_args, limits) {
        return res;
    }
    if func_name.starts_with("http_") {
        if let Some(res) = http::try_call_http(func_name, eval_args, limits) {
            return res;
        }
        return Err(format!("Función http desconocida: {}", func_name));
    }
    if func_name.starts_with("queue_") {
        if let Some(res) = queue::try_call_queue(func_name, eval_args) {
            return res;
        }
        return Err(format!("Función queue desconocida: {}", func_name));
    }
    if func_name.starts_with("kv_") {
        if let Some(res) = kv_tx::try_call_kv(func_name, eval_args) {
            return res;
        }
        return Err(format!("Función kv desconocida: {}", func_name));
    }
    if func_name.starts_with("matrix_") {
        if let Some(res) = tensor::try_call_tensor(func_name, eval_args, stats, limits) {
            return res;
        }
        return Err(format!("Función matrix desconocida: {}", func_name));
    }

    Err(format!(
        "Función no encontrada (ni usuario ni stdlib): {}",
        func_name
    ))
}
