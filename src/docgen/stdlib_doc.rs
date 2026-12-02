use crate::mcp::introspect::format_type_expr;
use crate::stdlib::{self, StdlibSignature};

pub struct StdlibCategory {
    pub title: &'static str,
    pub description: &'static str,
    pub functions: Vec<StdlibFnDoc>,
}

pub struct StdlibFnDoc {
    pub name: String,
    pub signature: String,
    pub linear_note: &'static str,
}

fn categorize_fn(name: &str) -> &'static str {
    if name.starts_with("pg_") {
        "PostgreSQL v3.0 & Outbox Lineal (`PgCap` / `unique PgTx`)"
    } else if name.starts_with("mongo_") {
        "MongoDB 7 CQRS Read Model (`MongoCap` / `OP_MSG` + `BSON`)"
    } else if name.starts_with("config_") {
        "Configuración Multi-Stage CI/CD (`ConfigCap`)"
    } else if name.starts_with("http_") {
        "Servidor y Cliente HTTP/1.1 REST (`NetCap` / `unique HttpReply`)"
    } else if matches!(
        name,
        "fs_sandbox"
            | "fs_narrow"
            | "fs_readonly"
            | "fs_is_readonly"
            | "net_sandbox"
            | "net_narrow"
            | "net_allows"
            | "env_sandbox"
            | "env_get_or"
    ) {
        "Capacidades Zero-Trust (`FsCap`, `NetCap`, `EnvCap`)"
    } else if matches!(
        name,
        "sha256" | "hmac_sha256" | "constant_time_eq" | "seal_envelope" | "verify_envelope"
    ) {
        "Criptografía e Integridad Multi-Agente (FIPS 180-4 / RFC 2104)"
    } else if name.starts_with("matrix_") {
        "Motor Matricial 2D Contiguo + Perceus Zero-Copy (`unique Matrix`)"
    } else if name.starts_with("fs_") {
        "Sistema de Ficheros Atómico Confinado (`FsCap`)"
    } else if name.starts_with("json_") {
        "JSON Canónico Determinista (RFC 8259)"
    } else if name.starts_with("kv_") {
        "Almacén Transaccional en Memoria (`KvStore` / `unique KvTx`)"
    } else if name.starts_with("queue_") {
        "Colas Multi-Agente con Ack/Nack en Drop + DLQ (`QueueCap`)"
    } else if name.starts_with("sftp_") || name.starts_with("email_") {
        "Protocolos Empresariales Seguros (`SftpCap` / `EmailCap`)"
    } else {
        "Primitivas Base, Strings y Concurrencia"
    }
}

fn category_description(cat: &str) -> &'static str {
    match cat {
        "Configuración Multi-Stage CI/CD (`ConfigCap`)" => {
            "Fusión jerárquica determinista (`default.json` + `<stage>.json` + overrides `EnvCap`) con validación estricta de esquema entre stages CI/CD (`dev`, `staging`, `prod`)."
        }
        "PostgreSQL v3.0 & Outbox Lineal (`PgCap` / `unique PgTx`)" => {
            "Driver nativo sobre protocolo binario PostgreSQL v3.0 con autenticación SCRAM-SHA-256, consultas parametrizadas anti-SQLi ($1..$n) y ROLLBACK automático cuando Perceus libera `unique PgTx` sin `pg_commit`."
        }
        "MongoDB 7 CQRS Read Model (`MongoCap` / `OP_MSG` + `BSON`)" => {
            "Driver nativo BSON + OP_MSG (opCode 2013) confinado por `NetCap` para proyecciones de lectura CQRS idempotentes (`_id` upsert)."
        }
        "Servidor y Cliente HTTP/1.1 REST (`NetCap` / `unique HttpReply`)" => {
            "Sockets TCP reales confinados por `NetCap`. `unique HttpReply` garantiza envío automático de HTTP 500 en `Drop` si un handler aborta sin responder."
        }
        "Capacidades Zero-Trust (`FsCap`, `NetCap`, `EnvCap`)" => {
            "Modelo de capacidades de objeto sin autoridad ambiental: ningún módulo puede abrir ficheros, sockets ni leer variables de entorno sin recibir la capacidad explícita."
        }
        "Criptografía e Integridad Multi-Agente (FIPS 180-4 / RFC 2104)" => {
            "Primitivas criptográficas deterministas en Rust puro para autenticación en tiempo constante y sobres firmados anti-replay entre agentes."
        }
        "Motor Matricial 2D Contiguo + Perceus Zero-Copy (`unique Matrix`)" => {
            "Álgebra lineal 2D sobre buffers `f64` contiguos con mutación in-place cuando `Arc::strong_count == 1`."
        }
        "Sistema de Ficheros Atómico Confinado (`FsCap`)" => {
            "Lectura y escritura atómica (`tmp + rename`) resistente a path traversal (`..`) y escapes por enlaces simbólicos."
        }
        "JSON Canónico Determinista (RFC 8259)" => {
            "Serialización con claves ordenadas lexicográficamente (`BTreeMap`) e inspección tipada de objetos y arrays JSON."
        }
        "Almacén Transaccional en Memoria (`KvStore` / `unique KvTx`)" => {
            "Transacciones ACID en memoria con reversión automática en `PERCEUS_DROP` y snapshots verificados sobre `FsCap`."
        }
        "Colas Multi-Agente con Ack/Nack en Drop + DLQ (`QueueCap`)" => {
            "Mensajería con lease lineal `unique QueueMsg`: un fallo antes de `queue_ack` reencola automáticamente hasta derivar a la Dead-Letter Queue."
        }
        "Protocolos Empresariales Seguros (`SftpCap` / `EmailCap`)" => {
            "Transferencia con verificación SHA-256 sidecar y pasarela SMTP con lista blanca estricta de dominios anti-exfiltración."
        }
        _ => "Funciones polimórficas, manipulación de cadenas para enrutamiento y canales Share-Nothing.",
    }
}

fn format_sig(sig: &StdlibSignature) -> StdlibFnDoc {
    let params_str: Vec<String> = sig.params.iter().map(format_type_expr).collect();
    let ret_str = format_type_expr(&sig.return_type);
    let full = format!("fn {}({}) -> {}", sig.name, params_str.join(", "), ret_str);
    let has_unique = full.contains("unique ");
    let linear_note = if has_unique {
        "Lineal (`unique` — movido/consumido o `Drop` automático Perceus)"
    } else if full.contains("borrow ") {
        "Préstamo (`borrow` — sin transferencia de propiedad)"
    } else {
        "Valor puro / inmutable"
    };
    StdlibFnDoc {
        name: sig.name.to_string(),
        signature: full,
        linear_note,
    }
}

pub fn collect_stdlib_categories() -> Vec<StdlibCategory> {
    let ordered_cats = [
        "Capacidades Zero-Trust (`FsCap`, `NetCap`, `EnvCap`)",
        "Configuración Multi-Stage CI/CD (`ConfigCap`)",
        "Criptografía e Integridad Multi-Agente (FIPS 180-4 / RFC 2104)",
        "PostgreSQL v3.0 & Outbox Lineal (`PgCap` / `unique PgTx`)",
        "MongoDB 7 CQRS Read Model (`MongoCap` / `OP_MSG` + `BSON`)",
        "Servidor y Cliente HTTP/1.1 REST (`NetCap` / `unique HttpReply`)",
        "JSON Canónico Determinista (RFC 8259)",
        "Sistema de Ficheros Atómico Confinado (`FsCap`)",
        "Almacén Transaccional en Memoria (`KvStore` / `unique KvTx`)",
        "Colas Multi-Agente con Ack/Nack en Drop + DLQ (`QueueCap`)",
        "Protocolos Empresariales Seguros (`SftpCap` / `EmailCap`)",
        "Motor Matricial 2D Contiguo + Perceus Zero-Copy (`unique Matrix`)",
        "Primitivas Base, Strings y Concurrencia",
    ];

    let all_sigs = stdlib::fixed_signatures();
    let mut out = Vec::new();

    for cat in ordered_cats {
        let mut fns: Vec<StdlibFnDoc> = all_sigs
            .iter()
            .filter(|s| categorize_fn(s.name) == cat)
            .map(format_sig)
            .collect();

        if cat == "Servidor y Cliente HTTP/1.1 REST (`NetCap` / `unique HttpReply`)" {
            fns.insert(
                0,
                StdlibFnDoc {
                    name: "http_json".into(),
                    signature: "fn http_json(reply: unique HttpReply, status: Int, payload: Struct | List[Struct]) -> Unit".into(),
                    linear_note: "Lineal + Polimórfica (`unique` consumido, serializa `struct` a JSON canónico y genera schema OpenAPI 3.1)",
                },
            );
        }

        if cat == "Primitivas Base, Strings y Concurrencia" {
            let polymorphic = [
                ("print", "fn print(val: T) -> Unit", "Polimórfica"),
                ("to_string", "fn to_string(val: T) -> String", "Polimórfica"),
                ("json_stringify", "fn json_stringify(val: T) -> String", "JSON canónico determinista"),
                ("to_int", "fn to_int(val: Int | Float | Bool | String) -> Int", "Conversión explícita"),
                ("to_float", "fn to_float(val: Int | Float | String) -> Float", "Conversión explícita"),
                ("channel", "fn channel[T]() -> Channel[T]", "Canal Share-Nothing entre tasks"),
                ("send", "fn send(ch: Channel[T], unique msg: T) -> Unit", "Transfiere propiedad al canal"),
                ("recv", "fn recv(ch: Channel[T]) -> T", "Recepción bloqueante tipada"),
            ];
            for (n, s, note) in polymorphic {
                fns.insert(
                    0,
                    StdlibFnDoc {
                        name: n.into(),
                        signature: s.into(),
                        linear_note: note,
                    },
                );
            }
        }

        if !fns.is_empty() {
            out.push(StdlibCategory {
                title: cat,
                description: category_description(cat),
                functions: fns,
            });
        }
    }

    out
}

pub fn render_stdlib_markdown() -> String {
    let mut md = String::new();
    md.push_str("# Referencia Completa de la Librería Estándar (`nokymac stdlib`)\n\n");
    md.push_str("> Documento autogenerado directamente desde la tabla de símbolos del compilador (`nokymac doc`).\n\n");

    md.push_str("## 1. Capacidades y Recursos Lineales Opacos\n\n");
    md.push_str("| Tipo Opaco | Rol de Seguridad / Memoria |\n| :--- | :--- |\n");
    for ty in stdlib::builtin_opaque_types() {
        let desc = match *ty {
            "FsCap" => "Capacidad de sistema de ficheros confinada a un directorio raíz canónico.",
            "NetCap" => "Capacidad de red confinada a una lista blanca explícita de `host:puerto`.",
            "EnvCap" => "Capacidad de lectura de variables de entorno restringida por lista blanca.",
            "PgCap" => "Capacidad de conexión autenticada (SCRAM-SHA-256) a PostgreSQL v3.0.",
            "PgTx" => "Transacción SQL lineal (`unique PgTx`) con `ROLLBACK` automático en `PERCEUS_DROP`.",
            "MongoCap" => "Capacidad de proyección y lectura CQRS sobre MongoDB (`OP_MSG` + `BSON`).",
            "HttpListener" => "Socket servidor HTTP/1.1 activo autorizado por `NetCap`.",
            "HttpReply" => "Token lineal de respuesta HTTP (`unique HttpReply`) con auto-500 en `Drop`.",
            "QueueCap" => "Cola transaccional multi-agente con soporte integrado de Dead-Letter Queue.",
            "QueueMsg" => "Lease lineal de mensaje (`unique QueueMsg`) con reencolado automático en `Drop`.",
            "KvStore" => "Almacén clave-valor transaccional en memoria.",
            "KvTx" => "Transacción lineal en memoria (`unique KvTx`) con `ROLLBACK` automático en `Drop`.",
            "Matrix" => "Matriz 2D contigua `f64` con reutilización de buffer in-place Perceus.",
            "SftpCap" => "Cliente SFTP confinado con verificación criptográfica lateral `.sha256`.",
            "EmailCap" => "Pasarela de correo anti-exfiltración con dominios destinatarios restringidos.",
            _ => "Recurso nativo gestionado por el runtime.",
        };
        md.push_str(&format!("| `{}` | {} |\n", ty, desc));
    }

    md.push_str("\n## 2. Tipos Suma Predeclarados (ADTs sin Excepciones)\n\n");
    for (enum_name, variants) in stdlib::builtin_enums() {
        let vars: Vec<String> = variants
            .iter()
            .map(|v| {
                if v.parameters.is_empty() {
                    v.name.clone()
                } else {
                    let ps: Vec<String> = v.parameters.iter().map(format_type_expr).collect();
                    format!("{}({})", v.name, ps.join(", "))
                }
            })
            .collect();
        md.push_str(&format!("- **`{}`** = `{}`\n", enum_name, vars.join(" | ")));
    }

    md.push_str("\n## 3. Catálogo de Primitivas por Dominio\n\n");
    for cat in collect_stdlib_categories() {
        md.push_str(&format!("### {}\n\n{}\n\n", cat.title, cat.description));
        md.push_str("| Primitiva | Firma Estática | Semántica Lineal / Perceus |\n| :--- | :--- | :--- |\n");
        for f in cat.functions {
            md.push_str(&format!(
                "| `{}` | `{}` | {} |\n",
                f.name, f.signature, f.linear_note
            ));
        }
        md.push('\n');
    }

    md
}
