use crate::ir::*;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    String(String),
    Tensor(i64), // Para la prueba, un Tensor es solo un número (su tamaño o valor interno)
    Unit,
}

pub struct VirtualMachine {
    env: HashMap<String, Value>,
}

impl VirtualMachine {
    pub fn new() -> Self {
        Self { env: HashMap::new() }
    }

    pub fn execute_function(&mut self, func: &IrFunction, args: Vec<Value>) -> Result<Value, String> {
        // Cargar argumentos en el entorno
        for (i, param) in func.params.iter().enumerate() {
            if let Some(val) = args.get(i) {
                self.env.insert(param.name.clone(), val.clone());
            }
        }

        self.execute_block(&func.body)
    }

    fn execute_block(&mut self, stmts: &[IrStmt]) -> Result<Value, String> {
        for stmt in stmts {
            match stmt {
                IrStmt::Let { name, value } => {
                    let val = self.eval_expr(value)?;
                    self.env.insert(name.clone(), val);
                }
                IrStmt::Assign { target, value } => {
                    let val = self.eval_expr(value)?;
                    self.env.insert(target.clone(), val);
                }
                IrStmt::Expr(expr) => {
                    self.eval_expr(expr)?;
                }
                IrStmt::Drop(name) => {
                    // Magia Perceus en tiempo de ejecución: liberamos la memoria real
                    println!("  [VM-MEM] Liberando memoria (Drop): {}", name);
                    self.env.remove(name);
                }
                IrStmt::Dup(name) => {
                    println!("  [VM-MEM] Incrementando ref (Dup): {}", name);
                }
                IrStmt::Return(opt_expr) => {
                    return match opt_expr {
                        Some(expr) => self.eval_expr(expr),
                        None => Ok(Value::Unit),
                    };
                }
                IrStmt::Spawn(expr) => {
                    println!("  [VM-THREAD] Lanzando fibra concurrente aislada...");
                    // En una VM real, esto invocaría un std::thread o tokio::spawn
                    self.eval_expr(expr)?;
                }
                IrStmt::Sync(inner) => {
                    self.execute_block(inner)?;
                }
                IrStmt::Assert { condition, message } => {
                    println!("  [VM-CONTRACT] Evaluando contrato matemático...");
                    let val = self.eval_expr(condition)?;
                    if let Value::Bool(b) = val {
                        if !b {
                            return Err(format!("VIOLACIÓN DE CONTRATO: {}", message));
                        }
                        println!("  [VM-CONTRACT] ✅ Contrato superado.");
                    } else {
                        return Err("La condición del contrato no evaluó a un booleano".into());
                    }
                }
            }
        }
        Ok(Value::Unit)
    }

    fn eval_expr(&mut self, expr: &IrExpr) -> Result<Value, String> {
        match expr {
            IrExpr::Literal(crate::ast::Literal::Int(v)) => Ok(Value::Int(*v)),
            IrExpr::Literal(crate::ast::Literal::Float(v)) => Ok(Value::Float(*v)),
            IrExpr::Literal(crate::ast::Literal::Bool(v)) => Ok(Value::Bool(*v)),
            IrExpr::Literal(crate::ast::Literal::String(v)) => Ok(Value::String(v.clone())),
            
            IrExpr::Var(name) => {
                self.env.get(name).cloned().ok_or_else(|| format!("Variable no encontrada en VM: {}", name))
            }
            IrExpr::Move(name) => {
                // Magia Perceus: Move destructivo in-place. Sacamos el valor sin clonar.
                println!("  [VM-MEM] Movimiento destructivo (Move in-place): {}", name);
                self.env.remove(name).ok_or_else(|| format!("Variable vacía en Move: {}", name))
            }
            IrExpr::Call { callee, args } => {
                // Funciones Nativas Mockeadas para el test
                let func_name = match &**callee {
                    IrExpr::Var(n) | IrExpr::Move(n) => n.clone(),
                    _ => return Err("Solo soportamos llamadas directas en esta VM".into()),
                };

                let mut eval_args = Vec::new();
                for arg in args {
                    eval_args.push(self.eval_expr(arg)?);
                }

                // Built-ins de Nokyma para el pipeline
                match func_name.as_str() {
                    "calculate_metrics" => {
                        println!("  [VM-NATIVE] calculate_metrics() ejecutado en background.");
                        Ok(Value::Unit)
                    }
                    "normalize" => {
                        if let Value::Tensor(v) = eval_args[0] {
                            println!("  [VM-NATIVE] normalize() -> ajustando tensor.");
                            Ok(Value::Tensor(v + 10)) // Simulamos una transformación
                        } else {
                            Err("normalize espera un Tensor".into())
                        }
                    }
                    "compute" => {
                        if let (Value::Tensor(t), Value::Int(i)) = (&eval_args[0], &eval_args[1]) {
                            println!("  [VM-NATIVE] compute() -> operando tensor con {}.", i);
                            Ok(Value::Tensor(t * i)) // Simulamos el computo final
                        } else {
                            Err("compute espera (Tensor, Int)".into())
                        }
                    }
                    _ => Err(format!("Función nativa no encontrada: {}", func_name))
                }
            }
            IrExpr::FieldAccess { base, field } => {
                let base_val = self.eval_expr(base)?;
                // Mock: Si es un Tensor y piden "length", devolvemos su valor interno
                match (base_val, field.as_str()) {
                    (Value::Tensor(v), "length") => Ok(Value::Int(v)),
                    _ => Err(format!("Acceso a campo '{}' no soportado en este tipo", field))
                }
            }
            IrExpr::Binary { op, left, right } => {
                let l_val = self.eval_expr(left)?;
                let r_val = self.eval_expr(right)?;
                
                match (op, l_val, r_val) {
                    (crate::ast::BinaryOp::Gt, Value::Int(l), Value::Int(r)) => Ok(Value::Bool(l > r)),
                    (crate::ast::BinaryOp::Eq, Value::Int(l), Value::Int(r)) => Ok(Value::Bool(l == r)),
                    _ => Err("Operación binaria no implementada en la VM mock".into())
                }
            }
            _ => Err(format!("Expresión no soportada por la VM actual: {:?}", expr)),
        }
    }
}