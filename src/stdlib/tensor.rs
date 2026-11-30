use super::caps::NativeHandle;
use crate::runtime::vm::{MemoryStats, Value, VmLimits};
use std::sync::Arc;

/// Matriz 2D densa en orden fila-mayor (`row-major`) sobre memoria contigua `Arc<Vec<f64>>`.
/// Diseñada para localidad de caché CPU y reutilización in-place cero-copia con Perceus (`MoveVar`).
#[derive(Clone)]
pub struct MatrixData {
    pub rows: usize,
    pub cols: usize,
    pub data: Arc<Vec<f64>>,
}

impl MatrixData {
    pub fn checked_dims(rows: i64, cols: i64, limits: &VmLimits) -> Result<(usize, usize, usize), String> {
        if rows <= 0 || cols <= 0 {
            return Err(format!(
                "Dimensiones de Matrix inválidas: {}x{} (deben ser > 0)",
                rows, cols
            ));
        }
        let r = rows as usize;
        let c = cols as usize;
        let total = r
            .checked_mul(c)
            .ok_or_else(|| "Overflow al calcular tamaño de Matrix".to_string())?;
        limits.check_alloc(total, "Matrix")?;
        Ok((r, c, total))
    }

    /// Extrae el buffer mutable in-place si la referencia es única (Perceus `Move`),
    /// o clona en Copy-on-Write si existen lectores concurrentes/posteriores (`Dup`).
    fn into_mut_buffer(self, stats: &mut MemoryStats) -> (usize, usize, Vec<f64>) {
        let rows = self.rows;
        let cols = self.cols;
        match Arc::try_unwrap(self.data) {
            Ok(vec) => {
                stats.in_place_reuses += 1;
                (rows, cols, vec)
            }
            Err(shared) => (rows, cols, (*shared).clone()),
        }
    }

    fn into_value(rows: usize, cols: usize, buf: Vec<f64>) -> Value {
        Value::Handle(NativeHandle::Matrix(MatrixData {
            rows,
            cols,
            data: Arc::new(buf),
        }))
    }
}

fn take_matrix(val: Value, fn_name: &str) -> Result<MatrixData, String> {
    match val {
        Value::Handle(NativeHandle::Matrix(m)) => Ok(m),
        _ => Err(format!("{}: se esperaba un argumento Matrix", fn_name)),
    }
}

fn borrow_matrix<'a>(val: Option<&'a Value>, fn_name: &str) -> Result<&'a MatrixData, String> {
    match val {
        Some(Value::Handle(NativeHandle::Matrix(m))) => Ok(m),
        _ => Err(format!("{}: se esperaba un argumento Matrix", fn_name)),
    }
}

pub fn try_call_tensor(
    func_name: &str,
    mut args: Vec<Value>,
    stats: &mut MemoryStats,
    limits: &VmLimits,
) -> Option<Result<Value, String>> {
    match func_name {
        "matrix_zeros" => Some(match (args.first(), args.get(1)) {
            (Some(Value::Int(r)), Some(Value::Int(c))) => {
                MatrixData::checked_dims(*r, *c, limits)
                    .map(|(rows, cols, total)| MatrixData::into_value(rows, cols, vec![0.0; total]))
            }
            _ => Err("matrix_zeros espera (Int, Int)".into()),
        }),
        "matrix_fill" => Some(match (args.first(), args.get(1), args.get(2)) {
            (Some(Value::Int(r)), Some(Value::Int(c)), Some(Value::Float(v))) => {
                let val = *v;
                MatrixData::checked_dims(*r, *c, limits)
                    .map(|(rows, cols, total)| MatrixData::into_value(rows, cols, vec![val; total]))
            }
            _ => Err("matrix_fill espera (Int, Int, Float)".into()),
        }),
        "matrix_identity" => Some(match args.first() {
            Some(Value::Int(n)) => MatrixData::checked_dims(*n, *n, limits).map(|(dim, _, total)| {
                let mut buf = vec![0.0; total];
                for i in 0..dim {
                    buf[i * dim + i] = 1.0;
                }
                MatrixData::into_value(dim, dim, buf)
            }),
            _ => Err("matrix_identity espera (Int)".into()),
        }),
        "matrix_from_list" => Some(match (args.first(), args.get(1), args.get(2)) {
            (Some(Value::Int(r)), Some(Value::Int(c)), Some(Value::List(items))) => {
                match MatrixData::checked_dims(*r, *c, limits) {
                    Ok((rows, cols, total)) => {
                        if items.len() != total {
                            return Some(Err(format!(
                                "matrix_from_list: la lista tiene {} elementos, pero {}x{} requiere {}",
                                items.len(),
                                rows,
                                cols,
                                total
                            )));
                        }
                        let mut buf = Vec::with_capacity(total);
                        for item in items {
                            match item {
                                Value::Float(f) => buf.push(*f),
                                Value::Int(i) => buf.push(*i as f64),
                                _ => {
                                    return Some(Err(
                                        "matrix_from_list: los elementos deben ser Float".into(),
                                    ))
                                }
                            }
                        }
                        Ok(MatrixData::into_value(rows, cols, buf))
                    }
                    Err(e) => Err(e),
                }
            }
            _ => Err("matrix_from_list espera (Int, Int, List[Float])".into()),
        }),
        "matrix_to_list" => Some(match borrow_matrix(args.first(), "matrix_to_list") {
            Ok(m) => {
                if let Err(e) = limits.check_alloc(m.data.len(), "List") {
                    return Some(Err(e));
                }
                let list = m.data.iter().map(|&x| Value::Float(x)).collect();
                Ok(Value::List(list))
            }
            Err(e) => Err(e),
        }),
        "matrix_rows" => Some(
            borrow_matrix(args.first(), "matrix_rows").map(|m| Value::Int(m.rows as i64)),
        ),
        "matrix_cols" => Some(
            borrow_matrix(args.first(), "matrix_cols").map(|m| Value::Int(m.cols as i64)),
        ),
        "matrix_get" => Some(match (borrow_matrix(args.first(), "matrix_get"), args.get(1), args.get(2)) {
            (Ok(m), Some(Value::Int(r)), Some(Value::Int(c))) => {
                if *r < 0 || *c < 0 || (*r as usize) >= m.rows || (*c as usize) >= m.cols {
                    Err(format!(
                        "matrix_get: índice ({}, {}) fuera de rango para Matrix {}x{}",
                        r, c, m.rows, m.cols
                    ))
                } else {
                    Ok(Value::Float(m.data[(*r as usize) * m.cols + (*c as usize)]))
                }
            }
            (Err(e), _, _) => Err(e),
            _ => Err("matrix_get espera (Matrix, Int, Int)".into()),
        }),
        "matrix_set" => Some({
            if args.len() != 4 {
                return Some(Err("matrix_set espera (Matrix, Int, Int, Float)".into()));
            }
            let val = match args.pop() {
                Some(Value::Float(f)) => f,
                _ => return Some(Err("matrix_set: valor debe ser Float".into())),
            };
            let col = match args.pop() {
                Some(Value::Int(c)) => c,
                _ => return Some(Err("matrix_set: col debe ser Int".into())),
            };
            let row = match args.pop() {
                Some(Value::Int(r)) => r,
                _ => return Some(Err("matrix_set: row debe ser Int".into())),
            };
            let mat = match take_matrix(args.pop().unwrap(), "matrix_set") {
                Ok(m) => m,
                Err(e) => return Some(Err(e)),
            };
            if row < 0 || col < 0 || (row as usize) >= mat.rows || (col as usize) >= mat.cols {
                return Some(Err(format!(
                    "matrix_set: índice ({}, {}) fuera de rango para Matrix {}x{}",
                    row, col, mat.rows, mat.cols
                )));
            }
            let (rows, cols, mut buf) = mat.into_mut_buffer(stats);
            buf[(row as usize) * cols + (col as usize)] = val;
            Ok(MatrixData::into_value(rows, cols, buf))
        }),
        "matrix_scale" => Some({
            if args.len() != 2 {
                return Some(Err("matrix_scale espera (Matrix, Float)".into()));
            }
            let factor = match args.pop() {
                Some(Value::Float(f)) => f,
                _ => return Some(Err("matrix_scale: factor debe ser Float".into())),
            };
            let mat = match take_matrix(args.pop().unwrap(), "matrix_scale") {
                Ok(m) => m,
                Err(e) => return Some(Err(e)),
            };
            let (rows, cols, mut buf) = mat.into_mut_buffer(stats);
            for x in &mut buf {
                *x *= factor;
            }
            Ok(MatrixData::into_value(rows, cols, buf))
        }),
        "matrix_relu" => Some({
            if args.len() != 1 {
                return Some(Err("matrix_relu espera (Matrix)".into()));
            }
            let mat = match take_matrix(args.pop().unwrap(), "matrix_relu") {
                Ok(m) => m,
                Err(e) => return Some(Err(e)),
            };
            let (rows, cols, mut buf) = mat.into_mut_buffer(stats);
            for x in &mut buf {
                if *x < 0.0 {
                    *x = 0.0;
                }
            }
            Ok(MatrixData::into_value(rows, cols, buf))
        }),
        "matrix_add" | "matrix_sub" | "matrix_hadamard" => Some({
            if args.len() != 2 {
                return Some(Err(format!("{} espera (Matrix, Matrix)", func_name)));
            }
            let rhs = match take_matrix(args.pop().unwrap(), func_name) {
                Ok(m) => m,
                Err(e) => return Some(Err(e)),
            };
            let lhs = match take_matrix(args.pop().unwrap(), func_name) {
                Ok(m) => m,
                Err(e) => return Some(Err(e)),
            };
            if lhs.rows != rhs.rows || lhs.cols != rhs.cols {
                return Some(Err(format!(
                    "{}: dimensiones incompatibles ({}x{} vs {}x{})",
                    func_name, lhs.rows, lhs.cols, rhs.rows, rhs.cols
                )));
            }
            let rhs_slice = rhs.data.as_slice();
            let (rows, cols, mut buf) = lhs.into_mut_buffer(stats);
            match func_name {
                "matrix_add" => {
                    for (a, &b) in buf.iter_mut().zip(rhs_slice.iter()) {
                        *a += b;
                    }
                }
                "matrix_sub" => {
                    for (a, &b) in buf.iter_mut().zip(rhs_slice.iter()) {
                        *a -= b;
                    }
                }
                _ => {
                    for (a, &b) in buf.iter_mut().zip(rhs_slice.iter()) {
                        *a *= b;
                    }
                }
            }
            Ok(MatrixData::into_value(rows, cols, buf))
        }),
        "matrix_matmul" => Some({
            let a = match borrow_matrix(args.first(), "matrix_matmul") {
                Ok(m) => m,
                Err(e) => return Some(Err(e)),
            };
            let b = match borrow_matrix(args.get(1), "matrix_matmul") {
                Ok(m) => m,
                Err(e) => return Some(Err(e)),
            };
            if a.cols != b.rows {
                return Some(Err(format!(
                    "matrix_matmul: dimensiones incompatibles ({}x{} * {}x{})",
                    a.rows, a.cols, b.rows, b.cols
                )));
            }
            let m = a.rows;
            let k_dim = a.cols;
            let n = b.cols;
            let total = match m.checked_mul(n) {
                Some(t) => t,
                None => return Some(Err("Overflow en matrix_matmul".into())),
            };
            if let Err(e) = limits.check_alloc(total, "Matrix") {
                return Some(Err(e));
            }
            let mut out = vec![0.0; total];
            let a_slice = a.data.as_slice();
            let b_slice = b.data.as_slice();

            // Orden de bucle i-k-j para recorrido secuencial contiguo en L1/L2 cache
            for i in 0..m {
                let a_row = i * k_dim;
                let out_row = i * n;
                for k in 0..k_dim {
                    let a_ik = a_slice[a_row + k];
                    let b_row = k * n;
                    for j in 0..n {
                        out[out_row + j] += a_ik * b_slice[b_row + j];
                    }
                }
            }
            Ok(MatrixData::into_value(m, n, out))
        }),
        "matrix_transpose" => Some({
            let m = match borrow_matrix(args.first(), "matrix_transpose") {
                Ok(mat) => mat,
                Err(e) => return Some(Err(e)),
            };
            let mut out = vec![0.0; m.rows * m.cols];
            for r in 0..m.rows {
                for c in 0..m.cols {
                    out[c * m.rows + r] = m.data[r * m.cols + c];
                }
            }
            Ok(MatrixData::into_value(m.cols, m.rows, out))
        }),
        "matrix_sum" => Some(
            borrow_matrix(args.first(), "matrix_sum")
                .map(|m| Value::Float(m.data.iter().sum::<f64>())),
        ),
        "matrix_dot" => Some({
            let a = match borrow_matrix(args.first(), "matrix_dot") {
                Ok(m) => m,
                Err(e) => return Some(Err(e)),
            };
            let b = match borrow_matrix(args.get(1), "matrix_dot") {
                Ok(m) => m,
                Err(e) => return Some(Err(e)),
            };
            if a.rows != b.rows || a.cols != b.cols {
                return Some(Err(format!(
                    "matrix_dot: dimensiones incompatibles ({}x{} vs {}x{})",
                    a.rows, a.cols, b.rows, b.cols
                )));
            }
            let dot: f64 = a
                .data
                .iter()
                .zip(b.data.iter())
                .map(|(&x, &y)| x * y)
                .sum();
            Ok(Value::Float(dot))
        }),
        _ => None,
    }
}
