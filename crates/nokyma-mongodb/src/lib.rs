//! # `nokyma-mongodb` — Driver Binario MongoDB `OP_MSG` + `BSON` con Pool de Sockets
//!
//! Diseñado para proyecciones de lectura CQRS idempotentes (`upsert_doc`, `find_one`, `find_all`, `delete_one`)
//! y ejecución asíncrona en hilos de fondo.

pub mod bson;

use bson::{decode_bson_doc, encode_bson_doc, json_to_bson, BsonVal};
use nokyma_json::{parse_json_str, JsonVal};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

static MONGO_REQ_ID: AtomicI32 = AtomicI32::new(1);
const OP_MSG_CODE: i32 = 2013;
const MAX_IDLE_STREAMS: usize = 8;

/// Capacidad de acceso a MongoDB (`MongoCap`) confinada por `NetCap` con pool reutilizable de `TcpStream`.
#[derive(Clone)]
pub struct MongoCapData {
    pub endpoint: String,
    pub database: String,
    pool: Arc<Mutex<Vec<TcpStream>>>,
}

impl MongoCapData {
    pub fn connect_pooled(endpoint: String, database: String) -> Result<Self, String> {
        let cap = Self {
            endpoint,
            database: database.clone(),
            pool: Arc::new(Mutex::new(Vec::new())),
        };
        cap.send_command(vec![
            ("ping".into(), BsonVal::Int32(1)),
            ("$db".into(), BsonVal::Str(database)),
        ])?;
        Ok(cap)
    }

    pub fn idle_pool_len(&self) -> usize {
        self.pool.lock().map(|g| g.len()).unwrap_or(0)
    }

    fn dial_stream(&self) -> Result<TcpStream, String> {
        let stream = TcpStream::connect(&self.endpoint)
            .map_err(|e| format!("MongoDB: error conectando a '{}': {}", self.endpoint, e))?;
        let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
        Ok(stream)
    }

    fn acquire_stream(&self) -> Result<TcpStream, String> {
        if let Ok(mut guard) = self.pool.lock() {
            if let Some(s) = guard.pop() {
                return Ok(s);
            }
        }
        self.dial_stream()
    }

    fn release_stream(&self, stream: TcpStream) {
        if let Ok(mut guard) = self.pool.lock() {
            if guard.len() < MAX_IDLE_STREAMS {
                guard.push(stream);
            }
        }
    }

    fn send_on_stream(
        stream: &mut TcpStream,
        wire: &[u8],
    ) -> Result<BTreeMap<String, JsonVal>, String> {
        stream
            .write_all(wire)
            .and_then(|_| stream.flush())
            .map_err(|e| format!("MongoDB: error enviando OP_MSG: {}", e))?;

        let mut hdr = [0u8; 16];
        stream
            .read_exact(&mut hdr)
            .map_err(|e| format!("MongoDB: error leyendo cabecera respuesta: {}", e))?;
        let resp_len = i32::from_le_bytes(hdr[0..4].try_into().unwrap()) as usize;
        let op_code = i32::from_le_bytes(hdr[12..16].try_into().unwrap());
        if op_code != OP_MSG_CODE || resp_len < 21 {
            return Err(format!(
                "MongoDB: respuesta OP_MSG inválida (opCode={}, len={})",
                op_code, resp_len
            ));
        }

        let mut body = vec![0u8; resp_len - 16];
        stream
            .read_exact(&mut body)
            .map_err(|e| format!("MongoDB: error leyendo cuerpo OP_MSG: {}", e))?;
        if body[4] != 0x00 {
            return Err(format!("MongoDB: Section Kind {} inesperado", body[4]));
        }

        let (doc, _) = decode_bson_doc(&body[5..])?;
        Ok(doc)
    }

    pub fn send_command(
        &self,
        cmd_fields: Vec<(String, BsonVal)>,
    ) -> Result<BTreeMap<String, JsonVal>, String> {
        let bson_bytes = encode_bson_doc(&cmd_fields);
        let msg_len = (16 + 4 + 1 + bson_bytes.len()) as i32;
        let req_id = MONGO_REQ_ID.fetch_add(1, Ordering::Relaxed);

        let mut wire = Vec::with_capacity(msg_len as usize);
        wire.extend_from_slice(&msg_len.to_le_bytes());
        wire.extend_from_slice(&req_id.to_le_bytes());
        wire.extend_from_slice(&0i32.to_le_bytes());
        wire.extend_from_slice(&OP_MSG_CODE.to_le_bytes());
        wire.extend_from_slice(&0u32.to_le_bytes());
        wire.push(0x00);
        wire.extend_from_slice(&bson_bytes);

        let mut stream = self.acquire_stream()?;
        let doc = match Self::send_on_stream(&mut stream, &wire) {
            Ok(d) => {
                self.release_stream(stream);
                d
            }
            Err(_) => {
                let mut fresh = self.dial_stream()?;
                let d = Self::send_on_stream(&mut fresh, &wire)?;
                self.release_stream(fresh);
                d
            }
        };

        let ok_flag = match doc.get("ok") {
            Some(JsonVal::Num(n)) => *n >= 1.0,
            Some(JsonVal::Bool(b)) => *b,
            _ => false,
        };
        if !ok_flag {
            let msg = match doc.get("errmsg") {
                Some(JsonVal::Str(s)) => s.clone(),
                _ => "comando rechazado".into(),
            };
            return Err(format!("Error MongoDB: {}", msg));
        }
        if let Some(JsonVal::Arr(w_errs)) = doc.get("writeErrors") {
            if let Some(first) = w_errs.first() {
                return Err(format!(
                    "Error de escritura MongoDB: {}",
                    first.to_canonical_string()
                ));
            }
        }
        Ok(doc)
    }

    pub fn send_command_async(
        &self,
        cmd_fields: Vec<(String, BsonVal)>,
    ) -> JoinHandle<Result<BTreeMap<String, JsonVal>, String>> {
        let cap = self.clone();
        std::thread::spawn(move || cap.send_command(cmd_fields))
    }

    pub fn upsert_doc(&self, collection: &str, id: &str, doc_json: &str) -> Result<bool, String> {
        let mut obj = match parse_json_str(doc_json) {
            Ok(JsonVal::Obj(m)) => m,
            _ => {
                return Err(
                    "mongo_upsert_doc: doc_json debe ser un objeto JSON válido".into(),
                )
            }
        };
        obj.insert("_id".into(), JsonVal::Str(id.to_string()));
        let set_doc = json_to_bson(&JsonVal::Obj(obj));

        let update_spec = BsonVal::Doc(vec![
            (
                "q".into(),
                BsonVal::Doc(vec![("_id".into(), BsonVal::Str(id.to_string()))]),
            ),
            ("u".into(), BsonVal::Doc(vec![("$set".into(), set_doc)])),
            ("upsert".into(), BsonVal::Bool(true)),
        ]);

        self.send_command(vec![
            ("update".into(), BsonVal::Str(collection.to_string())),
            ("updates".into(), BsonVal::Arr(vec![update_spec])),
            ("$db".into(), BsonVal::Str(self.database.clone())),
        ])
        .map(|_| true)
    }

    pub fn find_one_canonical(&self, collection: &str, id: &str) -> Result<String, String> {
        let doc = self.send_command(vec![
            ("find".into(), BsonVal::Str(collection.to_string())),
            (
                "filter".into(),
                BsonVal::Doc(vec![("_id".into(), BsonVal::Str(id.to_string()))]),
            ),
            ("limit".into(), BsonVal::Int32(1)),
            ("$db".into(), BsonVal::Str(self.database.clone())),
        ])?;
        if let Some(JsonVal::Obj(cursor)) = doc.get("cursor") {
            if let Some(JsonVal::Arr(batch)) = cursor.get("firstBatch") {
                if let Some(first) = batch.first() {
                    return Ok(first.to_canonical_string());
                }
            }
        }
        Ok(String::new())
    }

    pub fn find_all_canonical(&self, collection: &str, filter_json: &str) -> Result<String, String> {
        let filter_bson = if filter_json.trim().is_empty() {
            BsonVal::Doc(vec![])
        } else {
            match parse_json_str(filter_json) {
                Ok(jv @ JsonVal::Obj(_)) => json_to_bson(&jv),
                _ => {
                    return Err(
                        "mongo_find_all: filter_json debe ser '{}' o un objeto JSON".into(),
                    )
                }
            }
        };
        let doc = self.send_command(vec![
            ("find".into(), BsonVal::Str(collection.to_string())),
            ("filter".into(), filter_bson),
            ("$db".into(), BsonVal::Str(self.database.clone())),
        ])?;
        if let Some(JsonVal::Obj(cursor)) = doc.get("cursor") {
            if let Some(JsonVal::Arr(batch)) = cursor.get("firstBatch") {
                return Ok(JsonVal::Arr(batch.clone()).to_canonical_string());
            }
        }
        Ok("[]".into())
    }

    pub fn delete_one(&self, collection: &str, id: &str) -> Result<bool, String> {
        let del_spec = BsonVal::Doc(vec![
            (
                "q".into(),
                BsonVal::Doc(vec![("_id".into(), BsonVal::Str(id.to_string()))]),
            ),
            ("limit".into(), BsonVal::Int32(1)),
        ]);
        let doc = self.send_command(vec![
            ("delete".into(), BsonVal::Str(collection.to_string())),
            ("deletes".into(), BsonVal::Arr(vec![del_spec])),
            ("$db".into(), BsonVal::Str(self.database.clone())),
        ])?;
        Ok(matches!(doc.get("n"), Some(JsonVal::Num(n)) if *n >= 1.0))
    }
}
