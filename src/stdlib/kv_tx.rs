use super::caps::{FsCapData, NativeHandle};
use super::json::{escape_json_str, parse_json_str, JsonVal};
use crate::runtime::vm::Value;
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::sync::{Arc, Mutex};

/// Estado interno de un almacén transaccional `KvStore`.
#[derive(Default)]
pub struct KvState {
    pub data: BTreeMap<String, String>,
    pub active_tx: bool,
    pub commits: usize,
    pub rollbacks: usize,
}

#[derive(Clone)]
pub struct KvStoreHandle(pub Arc<Mutex<KvState>>);

/// Transacción lineal (`unique KvTx`).
/// Si el compilador Perceus emite `Drop` sobre esta variable (por ejemplo en un `return` temprano)
/// antes de invocar `kv_commit(tx)`, el `Drop` de Rust revierte la transacción automáticamente.
pub struct KvTxInner {
    pub store: Arc<Mutex<KvState>>,
    pub staged_puts: BTreeMap<String, String>,
    pub staged_deletes: HashSet<String>,
    pub finalized: bool,
}

impl Drop for KvTxInner {
    fn drop(&mut self) {
        if !self.finalized {
            self.finalized = true;
            if let Ok(mut st) = self.store.lock() {
                st.active_tx = false;
                st.rollbacks += 1;
            }
        }
    }
}

#[derive(Clone)]
pub struct KvTxHandle(pub Arc<Mutex<KvTxInner>>);

fn borrow_store<'a>(val: Option<&'a Value>, fn_name: &str) -> Result<&'a KvStoreHandle, String> {
    match val {
        Some(Value::Handle(NativeHandle::KvStore(s))) => Ok(s),
        _ => Err(format!("{}: se esperaba KvStore", fn_name)),
    }
}

fn take_tx(val: Value, fn_name: &str) -> Result<KvTxHandle, String> {
    match val {
        Value::Handle(NativeHandle::KvTx(tx)) => Ok(tx),
        _ => Err(format!("{}: se esperaba unique KvTx", fn_name)),
    }
}

fn borrow_fs<'a>(val: Option<&'a Value>, fn_name: &str) -> Result<&'a FsCapData, String> {
    match val {
        Some(Value::Handle(NativeHandle::FsCap(c))) => Ok(c.as_ref()),
        _ => Err(format!("{}: se esperaba FsCap", fn_name)),
    }
}

pub fn try_call_kv(func_name: &str, mut args: Vec<Value>) -> Option<Result<Value, String>> {
    match func_name {
        "kv_open" => Some(Ok(Value::Handle(NativeHandle::KvStore(KvStoreHandle(
            Arc::new(Mutex::new(KvState::default())),
        ))))),
        "kv_get" => Some(match (borrow_store(args.first(), "kv_get"), args.get(1)) {
            (Ok(store), Some(Value::String(key))) => {
                let st = store.0.lock().map_err(|_| "Mutex KvStore envenenado".to_string());
                match st {
                    Ok(guard) => Ok(Value::String(
                        guard.data.get(key).cloned().unwrap_or_default(),
                    )),
                    Err(e) => Err(e),
                }
            }
            (Err(e), _) => Err(e),
            _ => Err("kv_get espera (KvStore, String)".into()),
        }),
        "kv_has" => Some(match (borrow_store(args.first(), "kv_has"), args.get(1)) {
            (Ok(store), Some(Value::String(key))) => {
                let guard = store.0.lock().unwrap();
                Ok(Value::Bool(guard.data.contains_key(key)))
            }
            (Err(e), _) => Err(e),
            _ => Err("kv_has espera (KvStore, String)".into()),
        }),
        "kv_len" => Some(borrow_store(args.first(), "kv_len").map(|s| {
            let guard = s.0.lock().unwrap();
            Value::Int(guard.data.len() as i64)
        })),
        "kv_commit_count" => Some(borrow_store(args.first(), "kv_commit_count").map(|s| {
            let guard = s.0.lock().unwrap();
            Value::Int(guard.commits as i64)
        })),
        "kv_rollback_count" => Some(borrow_store(args.first(), "kv_rollback_count").map(|s| {
            let guard = s.0.lock().unwrap();
            Value::Int(guard.rollbacks as i64)
        })),
        "kv_begin" => Some(match borrow_store(args.first(), "kv_begin") {
            Ok(store) => {
                let mut guard = store.0.lock().unwrap();
                if guard.active_tx {
                    return Some(Err(
                        "kv_begin: ya existe una transacción activa sobre este KvStore".into(),
                    ));
                }
                guard.active_tx = true;
                drop(guard);
                let tx = KvTxInner {
                    store: Arc::clone(&store.0),
                    staged_puts: BTreeMap::new(),
                    staged_deletes: HashSet::new(),
                    finalized: false,
                };
                Ok(Value::Handle(NativeHandle::KvTx(KvTxHandle(Arc::new(
                    Mutex::new(tx),
                )))))
            }
            Err(e) => Err(e),
        }),
        "kv_tx_put" => Some({
            if args.len() != 3 {
                return Some(Err("kv_tx_put espera (unique KvTx, String, String)".into()));
            }
            let val = match args.pop() {
                Some(Value::String(v)) => v,
                _ => return Some(Err("kv_tx_put: valor debe ser String".into())),
            };
            let key = match args.pop() {
                Some(Value::String(k)) => k,
                _ => return Some(Err("kv_tx_put: clave debe ser String".into())),
            };
            let tx = match take_tx(args.pop().unwrap(), "kv_tx_put") {
                Ok(t) => t,
                Err(e) => return Some(Err(e)),
            };
            {
                let mut inner = tx.0.lock().unwrap();
                if inner.finalized {
                    return Some(Err("kv_tx_put: la transacción ya fue finalizada".into()));
                }
                inner.staged_deletes.remove(&key);
                inner.staged_puts.insert(key, val);
            }
            Ok(Value::Handle(NativeHandle::KvTx(tx)))
        }),
        "kv_tx_delete" => Some({
            if args.len() != 2 {
                return Some(Err("kv_tx_delete espera (unique KvTx, String)".into()));
            }
            let key = match args.pop() {
                Some(Value::String(k)) => k,
                _ => return Some(Err("kv_tx_delete: clave debe ser String".into())),
            };
            let tx = match take_tx(args.pop().unwrap(), "kv_tx_delete") {
                Ok(t) => t,
                Err(e) => return Some(Err(e)),
            };
            {
                let mut inner = tx.0.lock().unwrap();
                if inner.finalized {
                    return Some(Err("kv_tx_delete: la transacción ya fue finalizada".into()));
                }
                inner.staged_puts.remove(&key);
                inner.staged_deletes.insert(key);
            }
            Ok(Value::Handle(NativeHandle::KvTx(tx)))
        }),
        "kv_commit" => Some({
            if args.len() != 1 {
                return Some(Err("kv_commit espera (unique KvTx)".into()));
            }
            let tx = match take_tx(args.pop().unwrap(), "kv_commit") {
                Ok(t) => t,
                Err(e) => return Some(Err(e)),
            };
            let mut inner = tx.0.lock().unwrap();
            if inner.finalized {
                return Some(Err("kv_commit: la transacción ya fue finalizada".into()));
            }
            inner.finalized = true;
            let mut store_guard = inner.store.lock().unwrap();
            for del_k in &inner.staged_deletes {
                store_guard.data.remove(del_k);
            }
            for (k, v) in &inner.staged_puts {
                store_guard.data.insert(k.clone(), v.clone());
            }
            store_guard.active_tx = false;
            store_guard.commits += 1;
            Ok(Value::Bool(true))
        }),
        "kv_rollback" => Some({
            if args.len() != 1 {
                return Some(Err("kv_rollback espera (unique KvTx)".into()));
            }
            let tx = match take_tx(args.pop().unwrap(), "kv_rollback") {
                Ok(t) => t,
                Err(e) => return Some(Err(e)),
            };
            let mut inner = tx.0.lock().unwrap();
            if !inner.finalized {
                inner.finalized = true;
                let mut store_guard = inner.store.lock().unwrap();
                store_guard.active_tx = false;
                store_guard.rollbacks += 1;
            }
            Ok(Value::Bool(true))
        }),
        "kv_save_snapshot" => Some({
            let store = match borrow_store(args.first(), "kv_save_snapshot") {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let cap = match borrow_fs(args.get(1), "kv_save_snapshot") {
                Ok(c) => c,
                Err(e) => return Some(Err(e)),
            };
            if cap.read_only {
                return Some(Err("Violación FsCap: snapshot requiere capacidad de escritura".into()));
            }
            let rel_path = match args.get(2) {
                Some(Value::String(p)) => p,
                _ => return Some(Err("kv_save_snapshot espera (KvStore, FsCap, String)".into())),
            };
            let target = match cap.resolve_confined(rel_path, true) {
                Ok(t) => t,
                Err(e) => return Some(Err(e)),
            };
            let guard = store.0.lock().unwrap();
            let parts: Vec<String> = guard
                .data
                .iter()
                .map(|(k, v)| format!("{}:{}", escape_json_str(k), escape_json_str(v)))
                .collect();
            let json = format!("{{{}}}", parts.join(","));
            fs::write(&target, json.as_bytes())
                .map(|_| Value::Bool(true))
                .map_err(|e| format!("Error guardando snapshot: {}", e))
        }),
        "kv_load_snapshot" => Some({
            let cap = match borrow_fs(args.first(), "kv_load_snapshot") {
                Ok(c) => c,
                Err(e) => return Some(Err(e)),
            };
            let rel_path = match args.get(1) {
                Some(Value::String(p)) => p,
                _ => return Some(Err("kv_load_snapshot espera (FsCap, String)".into())),
            };
            let target = match cap.resolve_confined(rel_path, false) {
                Ok(t) => t,
                Err(e) => return Some(Err(e)),
            };
            let raw = match fs::read_to_string(&target) {
                Ok(s) => s,
                Err(e) => return Some(Err(format!("Error leyendo snapshot: {}", e))),
            };
            match parse_json_str(&raw) {
                Ok(JsonVal::Obj(map)) => {
                    let mut st = KvState::default();
                    for (k, v) in map {
                        if let JsonVal::Str(sv) = v {
                            st.data.insert(k, sv);
                        }
                    }
                    Ok(Value::Handle(NativeHandle::KvStore(KvStoreHandle(
                        Arc::new(Mutex::new(st)),
                    ))))
                }
                _ => Err("Snapshot KvStore corrupto: no es un objeto JSON válido".into()),
            }
        }),
        _ => None,
    }
}
