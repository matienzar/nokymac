pub mod bson;

use super::caps::{NativeHandle, NetCapData};
use super::json::{parse_json_str, JsonVal};
use crate::runtime::vm::Value;
use bson::{decode_bson_doc, encode_bson_doc, json_to_bson, BsonVal};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;
use std::time::Duration;

static MONGO_REQ_ID: AtomicI32 = AtomicI32::new(1);
const OP_MSG_CODE: i32 = 2013;

/// Capacidad de acceso a MongoDB (`MongoCap`) confinada por `NetCap` (CQRS Read Model).
#[derive(Clone)]
pub struct MongoCapData {
    pub endpoint: String,
    pub database: String,
}

impl MongoCapData {
    pub fn send_command(
        &self,
        cmd_fields: Vec<(String, BsonVal)>,
    ) -> Result<BTreeMap<String, JsonVal>, String> {
        let mut stream = TcpStream::connect(&self.endpoint)
            .map_err(|e| format!("MongoDB: error conectando a '{}': {}", self.endpoint, e))?;
        let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));

        let bson_bytes = encode_bson_doc(&cmd_fields);
        // Header (16) + flagBits (4) + kind=0 (1) + bson_bytes
        let msg_len = (16 + 4 + 1 + bson_bytes.len()) as i32;
        let req_id = MONGO_REQ_ID.fetch_add(1, Ordering::Relaxed);

        let mut wire = Vec::with_capacity(msg_len as usize);
        wire.extend_from_slice(&msg_len.to_le_bytes());
        wire.extend_from_slice(&req_id.to_le_bytes());
        wire.extend_from_slice(&0i32.to_le_bytes()); // responseTo = 0
        wire.extend_from_slice(&OP_MSG_CODE.to_le_bytes());
        wire.extend_from_slice(&0u32.to_le_bytes()); // flagBits = 0
        wire.push(0x00); // Section Kind 0: Body
        wire.extend_from_slice(&bson_bytes);

        stream
            .write_all(&wire)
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
}

fn borrow_net<'a>(val: Option<&'a Value>, fn_name: &str) -> Result<&'a NetCapData, String> {
    match val {
        Some(Value::Handle(NativeHandle::NetCap(c))) => Ok(c.as_ref()),
        _ => Err(format!("{}: se esperaba NetCap", fn_name)),
    }
}

fn borrow_mongo<'a>(val: Option<&'a Value>, fn_name: &str) -> Result<&'a MongoCapData, String> {
    match val {
        Some(Value::Handle(NativeHandle::MongoCap(c))) => Ok(c.as_ref()),
        _ => Err(format!("{}: se esperaba MongoCap", fn_name)),
    }
}

pub fn try_call_mongodb(func_name: &str, args: &[Value]) -> Option<Result<Value, String>> {
    match func_name {
        "mongo_connect" => Some({
            let net = match borrow_net(args.first(), "mongo_connect") {
                Ok(n) => n,
                Err(e) => return Some(Err(e)),
            };
            match (args.get(1), args.get(2)) {
                (Some(Value::String(endpoint)), Some(Value::String(database))) => {
                    if !net.allows(endpoint) {
                        return Some(Err(format!(
                            "Violación NetCap en mongo_connect: endpoint MongoDB '{}' no autorizado",
                            endpoint
                        )));
                    }
                    let cap = MongoCapData {
                        endpoint: endpoint.clone(),
                        database: database.clone(),
                    };
                    if let Err(e) = cap.send_command(vec![
                        ("ping".into(), BsonVal::Int32(1)),
                        ("$db".into(), BsonVal::Str(database.clone())),
                    ]) {
                        return Some(Err(e));
                    }
                    Ok(Value::Handle(NativeHandle::MongoCap(Arc::new(cap))))
                }
                _ => Err("mongo_connect espera (NetCap, String, String)".into()),
            }
        }),
        "mongo_upsert_doc" => Some({
            let mongo = match borrow_mongo(args.first(), "mongo_upsert_doc") {
                Ok(m) => m,
                Err(e) => return Some(Err(e)),
            };
            match (args.get(1), args.get(2), args.get(3)) {
                (
                    Some(Value::String(collection)),
                    Some(Value::String(id)),
                    Some(Value::String(doc_json)),
                ) => {
                    let mut obj = match parse_json_str(doc_json) {
                        Ok(JsonVal::Obj(m)) => m,
                        _ => {
                            return Some(Err(
                                "mongo_upsert_doc: doc_json debe ser un objeto JSON válido".into(),
                            ))
                        }
                    };
                    obj.insert("_id".into(), JsonVal::Str(id.clone()));
                    let set_doc = json_to_bson(&JsonVal::Obj(obj));

                    let update_spec = BsonVal::Doc(vec![
                        ("q".into(), BsonVal::Doc(vec![("_id".into(), BsonVal::Str(id.clone()))])),
                        ("u".into(), BsonVal::Doc(vec![("$set".into(), set_doc)])),
                        ("upsert".into(), BsonVal::Bool(true)),
                    ]);

                    mongo
                        .send_command(vec![
                            ("update".into(), BsonVal::Str(collection.clone())),
                            ("updates".into(), BsonVal::Arr(vec![update_spec])),
                            ("$db".into(), BsonVal::Str(mongo.database.clone())),
                        ])
                        .map(|_| Value::Bool(true))
                }
                _ => Err("mongo_upsert_doc espera (MongoCap, String, String, String)".into()),
            }
        }),
        "mongo_find_one" => Some({
            let mongo = match borrow_mongo(args.first(), "mongo_find_one") {
                Ok(m) => m,
                Err(e) => return Some(Err(e)),
            };
            match (args.get(1), args.get(2)) {
                (Some(Value::String(collection)), Some(Value::String(id))) => {
                    let resp = mongo.send_command(vec![
                        ("find".into(), BsonVal::Str(collection.clone())),
                        (
                            "filter".into(),
                            BsonVal::Doc(vec![("_id".into(), BsonVal::Str(id.clone()))]),
                        ),
                        ("limit".into(), BsonVal::Int32(1)),
                        ("$db".into(), BsonVal::Str(mongo.database.clone())),
                    ]);
                    match resp {
                        Ok(doc) => {
                            if let Some(JsonVal::Obj(cursor)) = doc.get("cursor") {
                                if let Some(JsonVal::Arr(batch)) = cursor.get("firstBatch") {
                                    if let Some(first) = batch.first() {
                                        return Some(Ok(Value::String(first.to_canonical_string())));
                                    }
                                }
                            }
                            Ok(Value::String(String::new()))
                        }
                        Err(e) => Err(e),
                    }
                }
                _ => Err("mongo_find_one espera (MongoCap, String, String)".into()),
            }
        }),
        "mongo_find_all" => Some({
            let mongo = match borrow_mongo(args.first(), "mongo_find_all") {
                Ok(m) => m,
                Err(e) => return Some(Err(e)),
            };
            match (args.get(1), args.get(2)) {
                (Some(Value::String(collection)), Some(Value::String(filter_json))) => {
                    let filter_bson = if filter_json.trim().is_empty() {
                        BsonVal::Doc(vec![])
                    } else {
                        match parse_json_str(filter_json) {
                            Ok(jv @ JsonVal::Obj(_)) => json_to_bson(&jv),
                            _ => {
                                return Some(Err(
                                    "mongo_find_all: filter_json debe ser '{}' o un objeto JSON"
                                        .into(),
                                ))
                            }
                        }
                    };
                    let resp = mongo.send_command(vec![
                        ("find".into(), BsonVal::Str(collection.clone())),
                        ("filter".into(), filter_bson),
                        ("$db".into(), BsonVal::Str(mongo.database.clone())),
                    ]);
                    match resp {
                        Ok(doc) => {
                            if let Some(JsonVal::Obj(cursor)) = doc.get("cursor") {
                                if let Some(JsonVal::Arr(batch)) = cursor.get("firstBatch") {
                                    return Some(Ok(Value::String(
                                        JsonVal::Arr(batch.clone()).to_canonical_string(),
                                    )));
                                }
                            }
                            Ok(Value::String("[]".into()))
                        }
                        Err(e) => Err(e),
                    }
                }
                _ => Err("mongo_find_all espera (MongoCap, String, String)".into()),
            }
        }),
        "mongo_delete_one" => Some({
            let mongo = match borrow_mongo(args.first(), "mongo_delete_one") {
                Ok(m) => m,
                Err(e) => return Some(Err(e)),
            };
            match (args.get(1), args.get(2)) {
                (Some(Value::String(collection)), Some(Value::String(id))) => {
                    let del_spec = BsonVal::Doc(vec![
                        ("q".into(), BsonVal::Doc(vec![("_id".into(), BsonVal::Str(id.clone()))])),
                        ("limit".into(), BsonVal::Int32(1)),
                    ]);
                    let resp = mongo.send_command(vec![
                        ("delete".into(), BsonVal::Str(collection.clone())),
                        ("deletes".into(), BsonVal::Arr(vec![del_spec])),
                        ("$db".into(), BsonVal::Str(mongo.database.clone())),
                    ]);
                    match resp {
                        Ok(doc) => {
                            let deleted = match doc.get("n") {
                                Some(JsonVal::Num(n)) => *n >= 1.0,
                                _ => false,
                            };
                            Ok(Value::Bool(deleted))
                        }
                        Err(e) => Err(e),
                    }
                }
                _ => Err("mongo_delete_one espera (MongoCap, String, String)".into()),
            }
        }),
        _ => None,
    }
}
