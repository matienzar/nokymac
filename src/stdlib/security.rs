pub use nokyma_sec::envelope::{seal_envelope_str, verify_envelope_str, EnvelopeOutcome};

use crate::runtime::vm::Value;
use nokyma_sec::{bytes_to_hex, constant_time_eq_bytes, hmac_sha256_bytes, sha256_bytes};

pub fn verify_envelope_val(secret: &str, raw: &str, min_seq: i64) -> Value {
    match verify_envelope_str(secret, raw, min_seq) {
        EnvelopeOutcome::Verified {
            sender,
            seq,
            payload,
        } => Value::Enum {
            enum_name: "EnvelopeResult".into(),
            variant: "Verified".into(),
            args: vec![Value::String(sender), Value::Int(seq), Value::String(payload)],
        },
        EnvelopeOutcome::Rejected(reason) => Value::Enum {
            enum_name: "EnvelopeResult".into(),
            variant: "Rejected".into(),
            args: vec![Value::String(reason)],
        },
    }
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
