//! # `nokyma-postgres` — Driver Binario PostgreSQL v3.0 con Pool y `unique PgTx` Lineal
//!
//! Implementa autenticación `SCRAM-SHA-256` (RFC 5802), Extended Query Protocol anti-SQLi (`$1..$n`),
//! pool reutilizable de conexiones autenticadas, ejecución asíncrona en segundo plano y
//! transacciones lineales `PgTxHandle` que ejecutan `ROLLBACK` automático en `Drop`.

pub mod scram;
pub mod wire;

use nokyma_json::JsonVal;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use wire::PgConn;

const MAX_IDLE_CONNS: usize = 8;

/// Capacidad de conexión a PostgreSQL confinada por `NetCap` con pool interno de sockets autenticados.
#[derive(Clone)]
pub struct PgCapData {
    pub endpoint: String,
    pub user: String,
    pub password: String,
    pub database: String,
    pool: Arc<Mutex<Vec<PgConn>>>,
}

impl PgCapData {
    pub fn connect_pooled(
        endpoint: String,
        user: String,
        password: String,
        database: String,
    ) -> Result<Self, String> {
        let initial = PgConn::connect(&endpoint, &user, &password, &database)?;
        Ok(Self {
            endpoint,
            user,
            password,
            database,
            pool: Arc::new(Mutex::new(vec![initial])),
        })
    }

    pub fn idle_pool_len(&self) -> usize {
        self.pool.lock().map(|g| g.len()).unwrap_or(0)
    }

    pub fn dial_fresh(&self) -> Result<PgConn, String> {
        PgConn::connect(&self.endpoint, &self.user, &self.password, &self.database)
    }

    pub fn acquire_conn(&self) -> Result<PgConn, String> {
        if let Ok(mut guard) = self.pool.lock() {
            if let Some(conn) = guard.pop() {
                return Ok(conn);
            }
        }
        self.dial_fresh()
    }

    pub fn release_conn(&self, conn: PgConn) {
        if let Ok(mut guard) = self.pool.lock() {
            if guard.len() < MAX_IDLE_CONNS {
                guard.push(conn);
            }
        }
    }

    /// Ejecuta una sentencia usando el pool (reconectando de forma transparente si un socket inactivo expiró).
    pub fn exec_pooled(&self, sql: &str, params: &[String]) -> Result<u64, String> {
        let mut conn = self.acquire_conn()?;
        let res = if params.is_empty() {
            conn.simple_exec(sql)
        } else {
            conn.query_params(sql, params).map(|(n, _)| n)
        };
        match res {
            Ok(n) => {
                self.release_conn(conn);
                Ok(n)
            }
            Err(e) if is_transport_err(&e) => {
                let mut fresh = self.dial_fresh()?;
                let retry = if params.is_empty() {
                    fresh.simple_exec(sql)?
                } else {
                    fresh.query_params(sql, params)?.0
                };
                self.release_conn(fresh);
                Ok(retry)
            }
            Err(e) => Err(e),
        }
    }

    /// Ejecuta un `SELECT` parametrizado sobre el pool devolviendo filas `JsonVal` directamente en memoria.
    pub fn query_rows_pooled(&self, sql: &str, params: &[String]) -> Result<Vec<JsonVal>, String> {
        let mut conn = self.acquire_conn()?;
        match conn.query_params(sql, params) {
            Ok((_, rows)) => {
                self.release_conn(conn);
                Ok(rows)
            }
            Err(e) if is_transport_err(&e) => {
                let mut fresh = self.dial_fresh()?;
                let (_, rows) = fresh.query_params(sql, params)?;
                self.release_conn(fresh);
                Ok(rows)
            }
            Err(e) => Err(e),
        }
    }

    /// Lanza una consulta parametrizada asíncrona sobre el pool en un hilo dedicado.
    pub fn query_rows_async(
        &self,
        sql: String,
        params: Vec<String>,
    ) -> JoinHandle<Result<Vec<JsonVal>, String>> {
        let cap = self.clone();
        std::thread::spawn(move || cap.query_rows_pooled(&sql, &params))
    }

    pub fn begin_tx(&self) -> Result<PgTxHandle, String> {
        let mut conn = self.acquire_conn()?;
        if let Err(e) = conn.simple_exec("BEGIN") {
            if is_transport_err(&e) {
                conn = self.dial_fresh()?;
                conn.simple_exec("BEGIN")?;
            } else {
                return Err(e);
            }
        }
        Ok(PgTxHandle(Arc::new(Mutex::new(PgTxInner {
            conn: Some(conn),
            pool: Some(Arc::clone(&self.pool)),
            finalized: false,
        }))))
    }
}

fn is_transport_err(err: &str) -> bool {
    err.contains("error leyendo") || err.contains("error de escritura TCP")
}

/// Transacción relacional lineal (`unique PgTx`) sobre PostgreSQL real.
/// Si Perceus ejecuta `PERCEUS_DROP` sin `pg_commit`, `Drop` envía `ROLLBACK` y recicla la conexión sana al pool.
pub struct PgTxInner {
    pub conn: Option<PgConn>,
    pub pool: Option<Arc<Mutex<Vec<PgConn>>>>,
    pub finalized: bool,
}

impl PgTxInner {
    pub fn return_to_pool(&mut self, conn: PgConn) {
        if let Some(pool) = &self.pool {
            if let Ok(mut guard) = pool.lock() {
                if guard.len() < MAX_IDLE_CONNS {
                    guard.push(conn);
                }
            }
        }
    }
}

impl Drop for PgTxInner {
    fn drop(&mut self) {
        if !self.finalized {
            self.finalized = true;
            if let Some(mut conn) = self.conn.take() {
                if conn.simple_exec("ROLLBACK").is_ok() {
                    self.return_to_pool(conn);
                }
            }
        }
    }
}

#[derive(Clone)]
pub struct PgTxHandle(pub Arc<Mutex<PgTxInner>>);
