use crate::frontend::ast::{BinaryOp, Literal};
use crate::ir::*;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    String(String),
    Tensor(i64),
    Struct {
        name: String,
        fields: HashMap<String, Value>,
    },
    Unit,
}

pub struct VirtualMachine {
    env: HashMap<String, Value>,
    functions: HashMap<String, IrFunction>, // <--- Registro global de funciones
}

impl VirtualMachine {
    pub fn new(module: &IrModule) -> Self {
        let mut functions = HashMap::new();
        for f in &module.functions {
            functions.insert(f.name.clone(), f.clone());
        }
        Self { 
            env: HashMap::new(),
            functions,
        }
    }

    pub fn execute_function(&mut self, func: &IrFunction, args: Vec<Value>) -> Result<Value, String> {
        // Inicializamos el entorno base
        self.env.clear();
        for (i, param) in func.params.iter().enumerate() {
            if let Some(val) = args.get(i) {
                self.env.insert(param.name.clone(), val.clone());
            }
        }

        self.execute_block(&func.body)
    }

    fn execute_block(&mut self, stmts: &[IrStmt]) -> Result<Value, String> {
        let mut last_val = Value::Unit;
        for stmt in stmts {
            match stmt {
                IrStmt::Let { name, value } => {
                    let val = self.eval_expr(value)?;
                    self.env.insert(name.clone(), val);
                    last_val = Value::Unit;
                }
                IrStmt::Assign { target, value } => {
                    let val = self.eval_expr(value)?;
                    self.env.insert(target.clone(), val);
                    last_val = Value::Unit;
                }
                IrStmt::Expr(expr) => {
                    last_val = self.eval_expr(expr)?;
                }
                IrStmt::Drop(name) => {
                    println!("  [VM-MEM] Liberando memoria (Drop): {}", name);
                    self.env.remove(name);
                    last_val = Value::Unit;
                }
                IrStmt::Dup(name) => {
                    println!("  [VM-MEM] Incrementando ref (Dup): {}", name);
                    last_val = Value::Unit;
                }
                IrStmt::Return(opt_expr) => {
                    return match opt_expr {
                        Some(expr) => self.eval_expr(expr),
                        None => Ok(Value::Unit),
                    };
                }
                IrStmt::Spawn(expr) => {
                    println!("  [VM-THREAD] Lanzando fibra concurrente aislada...");
                    self.eval_expr(expr)?;
                    last_val = Value::Unit;
                }
                IrStmt::Sync(inner) => {
                    last_val = self.execute_block(inner)?;
                }
                IrStmt::Assert { condition, message } => {
                    println!("  [VM-CONTRACT] Evaluando contrato...");
                    let val = self.eval_expr(condition)?;
                    if let Value::Bool(b) = val {
                        if !b {
                            return Err(format!("VIOLACIÓN DE CONTRATO: {}", message));
                        }
                        println!("  [VM-CONTRACT] ✅ Contrato superado.");
                    } else {
                        return Err("La condición del contrato no evaluó a un booleano".into());
                    }
                    last_val = Value::Unit;
                }
            }
        }
        Ok(last_val)
    }

    fn eval_expr(&mut self, expr: &IrExpr) -> Result<Value, String> {
        match expr {
            IrExpr::Literal(Literal::Int(v)) => Ok(Value::Int(*v)),
            IrExpr::Literal(Literal::Float(v)) => Ok(Value::Float(*v)),
            IrExpr::Literal(Literal::Bool(v)) => Ok(Value::Bool(*v)),
            IrExpr::Literal(Literal::String(v)) => Ok(Value::String(v.clone())),

            IrExpr::Var(name) => {
                self.env.get(name).cloned().ok_or_else(|| format!("Variable no encontrada en VM: {}", name))
            }
            IrExpr::Move(name) => {
                println!("  [VM-MEM] Movimiento destructivo (Move in-place): {}", name);
                self.env.remove(name).ok_or_else(|| format!("Variable vacía en Move: {}", name))
            }
            IrExpr::StructInit { name, fields } => {
                let mut eval_fields = HashMap::new();
                for (field_name, field_expr) in fields {
                    let val = self.eval_expr(field_expr)?;
                    eval_fields.insert(field_name.clone(), val);
                }
                Ok(Value::Struct {
                    name: name.clone(),
                    fields: eval_fields,
                })
            }
            IrExpr::If { condition, then_branch, else_branch } => {
                let cond_val = self.eval_expr(condition)?;
                match cond_val {
                    Value::Bool(true) => self.execute_block(then_branch),
                    Value::Bool(false) => {
                        if let Some(else_b) = else_branch {
                            self.execute_block(else_b)
                        } else {
                            Ok(Value::Unit)
                        }
                    }
                    _ => Err("La condición de 'if' no evaluó a Bool".into()),
                }
            }
            IrExpr::Call { callee, args } => {
                let func_name = match &**callee {
                    IrExpr::Var(n) | IrExpr::Move(n) => n.clone(),
                    _ => return Err("Solo soportamos llamadas directas en esta VM".into()),
                };

                let mut eval_args = Vec::new();
                for arg in args {
                    eval_args.push(self.eval_expr(arg)?);
                }

                // --- MAGIA: STACK FRAMES PARA LLAMADAS A FUNCIONES DE USUARIO ---
                if let Some(user_func) = self.functions.get(&func_name).cloned() {
                    // 1. Guardamos el estado actual (Environment)
                    let parent_env = std::mem::replace(&mut self.env, HashMap::new());
                    
                    // 2. Inyectamos los argumentos en el nuevo contexto
                    for (i, param) in user_func.params.iter().enumerate() {
                        if let Some(val) = eval_args.get(i) {
                            self.env.insert(param.name.clone(), val.clone());
                        }
                    }

                    // 3. Ejecutamos la función hija
                    let result = self.execute_block(&user_func.body);
                    
                    // 4. Restauramos el estado padre y devolvemos el valor
                    self.env = parent_env;
                    return result;
                }

                // Fallback a funciones Nativas mockeadas
                match func_name.as_str() {
                    "calculate_metrics" => {
                        println!("  [VM-NATIVE] calculate_metrics() ejecutado en background.");
                        Ok(Value::Unit)
                    }
                    "normalize" => {
                        if let Value::Tensor(v) = eval_args[0] {
                            Ok(Value::Tensor(v + 10))
                        } else {
                            Err("normalize espera un Tensor".into())
                        }
                    }
                    "compute" => {
                        if let (Value::Tensor(t), Value::Int(i)) = (&eval_args[0], &eval_args[1]) {
                            Ok(Value::Tensor(t * i))
                        } else {
                            Err("compute espera (Tensor, Int)".into())
                        }
                    }
                    _ => Err(format!("Función no encontrada (ni usuario ni nativa): {}", func_name)),
                }
            }
            IrExpr::FieldAccess { base, field } => {
                let base_val = self.eval_expr(base)?;
                match (base_val, field.as_str()) {
                    (Value::Tensor(v), "length") => Ok(Value::Int(v)),
                    (Value::Struct { name, fields }, f) => {
                        fields.get(f).cloned().ok_or_else(|| format!("Campo '{}' no existe en struct '{}'", f, name))
                    }
                    _ => Err(format!("Acceso a campo '{}' no soportado en este tipo", field)),
                }
            }
            IrExpr::Binary { op, left, right } => {
                let l_val = self.eval_expr(left)?;
                let r_val = self.eval_expr(right)?;

                match (op, l_val, r_val) {
                    (BinaryOp::Add, Value::Int(l), Value::Int(r)) => Ok(Value::Int(l + r)),
                    (BinaryOp::Sub, Value::Int(l), Value::Int(r)) => Ok(Value::Int(l - r)),
                    (BinaryOp::Mul, Value::Int(l), Value::Int(r)) => Ok(Value::Int(l * r)),
                    (BinaryOp::Div, Value::Int(l), Value::Int(r)) => {
                        if r == 0 { return Err("División por cero".into()); }
                        Ok(Value::Int(l / r))
                    }
                    (BinaryOp::Mod, Value::Int(l), Value::Int(r)) => {
                        if r == 0 { return Err("Módulo por cero".into()); }
                        Ok(Value::Int(l % r))
                    }
                    (BinaryOp::Gt, Value::Int(l), Value::Int(r)) => Ok(Value::Bool(l > r)),
                    (BinaryOp::Lt, Value::Int(l), Value::Int(r)) => Ok(Value::Bool(l < r)),
                    (BinaryOp::Gte, Value::Int(l), Value::Int(r)) => Ok(Value::Bool(l >= r)),
                    (BinaryOp::Lte, Value::Int(l), Value::Int(r)) => Ok(Value::Bool(l <= r)),
                    (BinaryOp::Eq, Value::Int(l), Value::Int(r)) => Ok(Value::Bool(l == r)),
                    (BinaryOp::Neq, Value::Int(l), Value::Int(r)) => Ok(Value::Bool(l != r)),
                    (BinaryOp::And, Value::Bool(l), Value::Bool(r)) => Ok(Value::Bool(l && r)),
                    (BinaryOp::Or, Value::Bool(l), Value::Bool(r)) => Ok(Value::Bool(l || r)),
                    (BinaryOp::Eq, Value::Bool(l), Value::Bool(r)) => Ok(Value::Bool(l == r)),
                    (BinaryOp::Neq, Value::Bool(l), Value::Bool(r)) => Ok(Value::Bool(l != r)),
                    _ => Err(format!("Operador binario {:?} no soportado", op)),
                }
            }
            _ => Err(format!("Expresión no soportada por la VM actual: {:?}", expr)),
        }
    }
}