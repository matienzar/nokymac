pub mod scram;
pub mod wire;

use super::caps::{NativeHandle, NetCapData};
use super::json::JsonVal;
use crate::runtime::vm::Value;
use std::sync::{Arc, Mutex};
use wire::PgConn;

/// Capacidad de conexión a PostgreSQL confinada por `NetCap`.
#[derive(Clone)]
pub struct PgCapData {
    pub endpoint: String,
    pub user: String,
    pub password: String,
    pub database: String,
}

impl PgCapData {
    fn open_conn(&self) -> Result<PgConn, String> {
        PgConn::connect(&self.endpoint, &self.user, &self.password, &self.database)
    }
}

/// Transacción relacional lineal (`unique PgTx`) sobre PostgreSQL real.
/// Si Perceus ejecuta `PERCEUS_DROP` sobre esta variable (por ejemplo en un `return` temprano)
/// antes de llamar a `pg_commit(tx)`, el `Drop` envía `ROLLBACK` automáticamente al servidor SQL.
pub struct PgTxInner {
    pub conn: Option<PgConn>,
    pub finalized: bool,
}

impl Drop for PgTxInner {
    fn drop(&mut self) {
        if !self.finalized {
            self.finalized = true;
            if let Some(mut conn) = self.conn.take() {
                let _ = conn.simple_exec("ROLLBACK");
            }
        }
    }
}

#[derive(Clone)]
pub struct PgTxHandle(pub Arc<Mutex<PgTxInner>>);

fn borrow_net<'a>(val: Option<&'a Value>, fn_name: &str) -> Result<&'a NetCapData, String> {
    match val {
        Some(Value::Handle(NativeHandle::NetCap(c))) => Ok(c.as_ref()),
        _ => Err(format!("{}: se esperaba NetCap", fn_name)),
    }
}

fn borrow_pg<'a>(val: Option<&'a Value>, fn_name: &str) -> Result<&'a PgCapData, String> {
    match val {
        Some(Value::Handle(NativeHandle::PgCap(c))) => Ok(c.as_ref()),
        _ => Err(format!("{}: se esperaba PgCap", fn_name)),
    }
}

fn take_pg_tx(val: Value, fn_name: &str) -> Result<PgTxHandle, String> {
    match val {
        Value::Handle(NativeHandle::PgTx(tx)) => Ok(tx),
        _ => Err(format!("{}: se esperaba unique PgTx", fn_name)),
    }
}

fn extract_string_list(val: Option<&Value>, fn_name: &str) -> Result<Vec<String>, String> {
    match val {
        Some(Value::List(items)) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                match item {
                    Value::String(s) => out.push(s.clone()),
                    other => {
                        return Err(format!(
                            "{}: todos los parámetros SQL deben ser String, encontrado {:?}",
                            fn_name, other
                        ))
                    }
                }
            }
            Ok(out)
        }
        _ => Err(format!("{}: se esperaba List[String] para parámetros SQL", fn_name)),
    }
}

pub fn try_call_postgres(func_name: &str, mut args: Vec<Value>) -> Option<Result<Value, String>> {
    match func_name {
        "pg_connect" => Some({
            let net = match borrow_net(args.first(), "pg_connect") {
                Ok(n) => n,
                Err(e) => return Some(Err(e)),
            };
            match (args.get(1), args.get(2), args.get(3), args.get(4)) {
                (
                    Some(Value::String(endpoint)),
                    Some(Value::String(user)),
                    Some(Value::String(password)),
                    Some(Value::String(database)),
                ) => {
                    if !net.allows(endpoint) {
                        return Some(Err(format!(
                            "Violación NetCap en pg_connect: endpoint PostgreSQL '{}' no autorizado",
                            endpoint
                        )));
                    }
                    let cap = PgCapData {
                        endpoint: endpoint.clone(),
                        user: user.clone(),
                        password: password.clone(),
                        database: database.clone(),
                    };
                    // Validar conectividad y credenciales inmediatamente
                    if let Err(e) = cap.open_conn() {
                        return Some(Err(e));
                    }
                    Ok(Value::Handle(NativeHandle::PgCap(Arc::new(cap))))
                }
                _ => Err("pg_connect espera (NetCap, String, String, String, String)".into()),
            }
        }),
        "pg_exec" => Some({
            let pg = match borrow_pg(args.first(), "pg_exec") {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            let sql = match args.get(1) {
                Some(Value::String(s)) => s,
                _ => return Some(Err("pg_exec espera SQL String en arg 2".into())),
            };
            let params = match extract_string_list(args.get(2), "pg_exec") {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            let mut conn = match pg.open_conn() {
                Ok(c) => c,
                Err(e) => return Some(Err(e)),
            };
            let res = if params.is_empty() {
                conn.simple_exec(sql)
            } else {
                conn.query_params(sql, &params).map(|(n, _)| n)
            };
            res.map(|n| Value::Int(n as i64))
        }),
        "pg_query_json" => Some({
            let pg = match borrow_pg(args.first(), "pg_query_json") {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            let sql = match args.get(1) {
                Some(Value::String(s)) => s,
                _ => return Some(Err("pg_query_json espera SQL String en arg 2".into())),
            };
            let params = match extract_string_list(args.get(2), "pg_query_json") {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            let mut conn = match pg.open_conn() {
                Ok(c) => c,
                Err(e) => return Some(Err(e)),
            };
            conn.query_params(sql, &params)
                .map(|(_, rows)| Value::String(JsonVal::Arr(rows).to_canonical_string()))
        }),
        "pg_query_doc" => Some({
            let pg = match borrow_pg(args.first(), "pg_query_doc") {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            let sql = match args.get(1) {
                Some(Value::String(s)) => s,
                _ => return Some(Err("pg_query_doc espera SQL String en arg 2".into())),
            };
            let params = match extract_string_list(args.get(2), "pg_query_doc") {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            let mut conn = match pg.open_conn() {
                Ok(c) => c,
                Err(e) => return Some(Err(e)),
            };
            conn.query_params(sql, &params).map(|(_, rows)| {
                Value::Handle(NativeHandle::JsonDoc(Arc::new(JsonVal::Arr(rows))))
            })
        }),
        "pg_begin" => Some({
            let pg = match borrow_pg(args.first(), "pg_begin") {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            let mut conn = match pg.open_conn() {
                Ok(c) => c,
                Err(e) => return Some(Err(e)),
            };
            if let Err(e) = conn.simple_exec("BEGIN") {
                return Some(Err(e));
            }
            Ok(Value::Handle(NativeHandle::PgTx(PgTxHandle(Arc::new(
                Mutex::new(PgTxInner {
                    conn: Some(conn),
                    finalized: false,
                }),
            )))))
        }),
        "pg_tx_exec" => Some({
            if args.len() != 3 {
                return Some(Err(
                    "pg_tx_exec espera (unique PgTx, String, List[String])".into(),
                ));
            }
            let params = match extract_string_list(args.get(2), "pg_tx_exec") {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            args.pop();
            let sql = match args.pop() {
                Some(Value::String(s)) => s,
                _ => return Some(Err("pg_tx_exec: sql debe ser String".into())),
            };
            let tx = match take_pg_tx(args.pop().unwrap(), "pg_tx_exec") {
                Ok(t) => t,
                Err(e) => return Some(Err(e)),
            };
            {
                let mut guard = tx.0.lock().unwrap();
                if guard.finalized {
                    return Some(Err("pg_tx_exec: la transacción PgTx ya fue cerrada".into()));
                }
                let conn = match guard.conn.as_mut() {
                    Some(c) => c,
                    None => return Some(Err("PgTx sin conexión".into())),
                };
                let res = if params.is_empty() {
                    conn.simple_exec(&sql)
                } else {
                    conn.query_params(&sql, &params).map(|(n, _)| n)
                };
                if let Err(e) = res {
                    return Some(Err(e));
                }
            }
            Ok(Value::Handle(NativeHandle::PgTx(tx)))
        }),
        "pg_tx_query_json" => Some({
            let tx_ref = match args.first() {
                Some(Value::Handle(NativeHandle::PgTx(t))) => t.clone(),
                _ => return Some(Err("pg_tx_query_json espera (borrow PgTx, String, List[String])".into())),
            };
            let sql = match args.get(1) {
                Some(Value::String(s)) => s,
                _ => return Some(Err("pg_tx_query_json: sql debe ser String".into())),
            };
            let params = match extract_string_list(args.get(2), "pg_tx_query_json") {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            let mut guard = tx_ref.0.lock().unwrap();
            if guard.finalized {
                return Some(Err("pg_tx_query_json: PgTx ya finalizada".into()));
            }
            let conn = match guard.conn.as_mut() {
                Some(c) => c,
                None => return Some(Err("PgTx sin conexión activa".into())),
            };
            conn.query_params(sql, &params)
                .map(|(_, rows)| Value::String(JsonVal::Arr(rows).to_canonical_string()))
        }),
        "pg_tx_query_doc" => Some({
            let tx_ref = match args.first() {
                Some(Value::Handle(NativeHandle::PgTx(t))) => t.clone(),
                _ => {
                    return Some(Err(
                        "pg_tx_query_doc espera (borrow PgTx, String, List[String])".into(),
                    ))
                }
            };
            let sql = match args.get(1) {
                Some(Value::String(s)) => s,
                _ => return Some(Err("pg_tx_query_doc: sql debe ser String".into())),
            };
            let params = match extract_string_list(args.get(2), "pg_tx_query_doc") {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            let mut guard = tx_ref.0.lock().unwrap();
            if guard.finalized {
                return Some(Err("pg_tx_query_doc: PgTx ya finalizada".into()));
            }
            let conn = match guard.conn.as_mut() {
                Some(c) => c,
                None => return Some(Err("PgTx sin conexión activa".into())),
            };
            conn.query_params(sql, &params).map(|(_, rows)| {
                Value::Handle(NativeHandle::JsonDoc(Arc::new(JsonVal::Arr(rows))))
            })
        }),
        "pg_commit" => Some({
            if args.len() != 1 {
                return Some(Err("pg_commit espera (unique PgTx)".into()));
            }
            let tx = match take_pg_tx(args.pop().unwrap(), "pg_commit") {
                Ok(t) => t,
                Err(e) => return Some(Err(e)),
            };
            let mut guard = tx.0.lock().unwrap();
            if guard.finalized {
                return Some(Err("pg_commit: PgTx ya finalizada".into()));
            }
            guard.finalized = true;
            let mut conn = match guard.conn.take() {
                Some(c) => c,
                None => return Some(Err("PgTx sin conexión".into())),
            };
            conn.simple_exec("COMMIT").map(|_| Value::Bool(true))
        }),
        "pg_rollback" => Some({
            if args.len() != 1 {
                return Some(Err("pg_rollback espera (unique PgTx)".into()));
            }
            let tx = match take_pg_tx(args.pop().unwrap(), "pg_rollback") {
                Ok(t) => t,
                Err(e) => return Some(Err(e)),
            };
            let mut guard = tx.0.lock().unwrap();
            if !guard.finalized {
                guard.finalized = true;
                if let Some(mut conn) = guard.conn.take() {
                    let _ = conn.simple_exec("ROLLBACK");
                }
            }
            Ok(Value::Bool(true))
        }),
        _ => None,
    }
}
