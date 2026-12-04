//! # `nokyma-sec` — Capacidades Zero-Trust, Configuración Multi-Stage y Criptografía Pura
//!
//! Núcleo de seguridad sin autoridad ambiental de Nokyma (`FsCap`, `NetCap`, `EnvCap`, `ConfigCap`),
//! primitiva `SHA-256` (FIPS 180-4), `HMAC-SHA256` (RFC 2104) y sobres autenticados anti-replay.

pub mod caps;
pub mod config;
pub mod crypto;
pub mod envelope;

pub use caps::{EnvCapData, FsCapData, NetCapData};
pub use config::{load_and_validate_stage_config, lookup_dotted, ConfigCapData};
pub use crypto::{
    bytes_to_hex, constant_time_eq_bytes, hex_to_bytes, hmac_sha256_bytes, sha256_bytes,
};
pub use envelope::{seal_envelope_str, verify_envelope_str, EnvelopeOutcome};
