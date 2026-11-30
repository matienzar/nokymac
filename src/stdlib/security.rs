use super::crypto::{bytes_to_hex, constant_time_eq_bytes, hmac_sha256_bytes, sha256_bytes};
use crate::runtime::vm::Value;

const ENV_PREFIX: &str = "NKE1:";

fn rejected(reason: &str) -> Value {
    Value::Enum {
        enum_name: "EnvelopeResult".into(),
        variant: "Rejected".into(),
        args: vec![Value::String(reason.into())],
    }
}

fn verified(sender: String, seq: i64, payload: String) -> Value {
    Value::Enum {
        enum_name: "EnvelopeResult".into(),
        variant: "Verified".into(),
        args: vec![Value::String(sender), Value::Int(seq), Value::String(payload)],
    }
}

fn canonical_mac_input(sender: &str, seq: i64, payload: &str) -> String {
    format!("NOKYMA-ENV-V1|{}:{}|{}|{}", sender.len(), sender, seq, payload)
}

pub fn seal_envelope_str(
    secret: &str,
    sender: &str,
    seq: i64,
    payload: &str,
) -> Result<String, String> {
    if secret.len() < 8 {
        return Err("seal_envelope: la clave secreta debe tener al menos 8 bytes".into());
    }
    if sender.trim().is_empty() {
        return Err("seal_envelope: el identificador de agente emisor no puede estar vacío".into());
    }
    if seq < 0 {
        return Err("seal_envelope: el número de secuencia no puede ser negativo".into());
    }

    let mac_input = canonical_mac_input(sender, seq, payload);
    let mac_hex = bytes_to_hex(&hmac_sha256_bytes(secret.as_bytes(), mac_input.as_bytes()));
    Ok(format!(
        "{}{}:{}:{}:{}:{}",
        ENV_PREFIX,
        sender.len(),
        sender,
        seq,
        mac_hex,
        payload
    ))
}

pub fn verify_envelope_val(secret: &str, raw: &str, min_seq: i64) -> Value {
    if secret.len() < 8 {
        return rejected("clave_demasiado_corta");
    }
    let rest = match raw.strip_prefix(ENV_PREFIX) {
        Some(r) => r,
        None => return rejected("formato_sobre_invalido"),
    };

    let (len_str, after_len) = match rest.split_once(':') {
        Some(pair) => pair,
        None => return rejected("formato_longitud_invalido"),
    };
    let sender_len: usize = match len_str.parse() {
        Ok(n) if n > 0 && after_len.len() > n => n,
        _ => return rejected("longitud_emisor_invalida"),
    };
    if !after_len.is_char_boundary(sender_len) {
        return rejected("emisor_utf8_invalido");
    }

    let sender = &after_len[..sender_len];
    let after_sender = &after_len[sender_len..];
    let after_sender = match after_sender.strip_prefix(':') {
        Some(s) => s,
        None => return rejected("separador_emisor_invalido"),
    };

    let (seq_str, after_seq) = match after_sender.split_once(':') {
        Some(pair) => pair,
        None => return rejected("formato_secuencia_invalido"),
    };
    let seq: i64 = match seq_str.parse() {
        Ok(s) if s >= 0 => s,
        _ => return rejected("secuencia_invalida"),
    };

    if after_seq.len() < 65 || !after_seq.is_char_boundary(64) || &after_seq[64..65] != ":" {
        return rejected("formato_mac_invalido");
    }
    let provided_mac = &after_seq[..64];
    let payload = &after_seq[65..];

    let expected_input = canonical_mac_input(sender, seq, payload);
    let expected_mac = bytes_to_hex(&hmac_sha256_bytes(
        secret.as_bytes(),
        expected_input.as_bytes(),
    ));

    if !constant_time_eq_bytes(provided_mac.as_bytes(), expected_mac.as_bytes()) {
        return rejected("firma_invalida_posible_intruso");
    }

    if seq < min_seq {
        return rejected("replay_detectado_secuencia_antigua");
    }

    verified(sender.to_string(), seq, payload.to_string())
}

pub fn try_call_security(func_name: &str, args: &[Value]) -> Option<Result<Value, String>> {
    match func_name {
        "sha256" => Some(match args.first() {
            Some(Value::String(s)) => Ok(Value::String(bytes_to_hex(&sha256_bytes(s.as_bytes())))),
            _ => Err("sha256 espera (String)".into()),
        }),
        "hmac_sha256" => Some(match (args.first(), args.get(1)) {
            (Some(Value::String(key)), Some(Value::String(msg))) => Ok(Value::String(
                bytes_to_hex(&hmac_sha256_bytes(key.as_bytes(), msg.as_bytes())),
            )),
            _ => Err("hmac_sha256 espera (String, String)".into()),
        }),
        "constant_time_eq" => Some(match (args.first(), args.get(1)) {
            (Some(Value::String(a)), Some(Value::String(b))) => {
                Ok(Value::Bool(constant_time_eq_bytes(a.as_bytes(), b.as_bytes())))
            }
            _ => Err("constant_time_eq espera (String, String)".into()),
        }),
        "seal_envelope" => Some(
            match (args.first(), args.get(1), args.get(2), args.get(3)) {
                (
                    Some(Value::String(secret)),
                    Some(Value::String(sender)),
                    Some(Value::Int(seq)),
                    Some(Value::String(payload)),
                ) => seal_envelope_str(secret, sender, *seq, payload).map(Value::String),
                _ => Err("seal_envelope espera (String, String, Int, String)".into()),
            },
        ),
        "verify_envelope" => Some(match (args.first(), args.get(1), args.get(2)) {
            (
                Some(Value::String(secret)),
                Some(Value::String(raw)),
                Some(Value::Int(min_seq)),
            ) => Ok(verify_envelope_val(secret, raw, *min_seq)),
            _ => Err("verify_envelope espera (String, String, Int)".into()),
        }),
        _ => None,
    }
}
