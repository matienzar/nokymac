use crate::frontend::ast::{BinaryOp, Literal, UnaryOp};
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

enum BlockFlow {
    Next(Value),
    Return(Value),
}

macro_rules! eval_val {
    ($self:expr, $expr:expr) => {
        match $self.eval_expr($expr)? {
            BlockFlow::Next(v) => v,
            BlockFlow::Return(v) => return Ok(BlockFlow::Return(v)),
        }
    };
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

        match self.execute_block(&func.body)? {
            BlockFlow::Next(v) | BlockFlow::Return(v) => Ok(v),
        }
    }

    fn execute_block(&mut self, stmts: &[IrStmt]) -> Result<BlockFlow, String> {
        let mut last_val = Value::Unit;
        for stmt in stmts {
            match stmt {
                IrStmt::Let { name, value } => {
                    let val = eval_val!(self, value);
                    self.env.insert(name.clone(), val);
                    last_val = Value::Unit;
                }
                IrStmt::Assign { target, value } => {
                    let val = eval_val!(self, value);
                    self.env.insert(target.clone(), val);
                    last_val = Value::Unit;
                }
                IrStmt::While { condition, body } => {
                    loop {
                        let cond_val = eval_val!(self, condition);
                        match cond_val {
                            Value::Bool(true) => {
                                match self.execute_block(body)? {
                                    BlockFlow::Return(v) => return Ok(BlockFlow::Return(v)),
                                    BlockFlow::Next(_) => {}
                                }
                            }
                            Value::Bool(false) => break,
                            _ => return Err("La condición de 'while' no evaluó a Bool".into()),
                        }
                    }
                    last_val = Value::Unit;
                }
                IrStmt::Expr(expr) => {
                    last_val = eval_val!(self, expr);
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
                    let ret_val = match opt_expr {
                        Some(expr) => eval_val!(self, expr),
                        None => Value::Unit,
                    };
                    return Ok(BlockFlow::Return(ret_val));
                }
                IrStmt::Spawn(expr) => {
                    println!("  [VM-THREAD] Lanzando fibra concurrente aislada...");
                    let _ = eval_val!(self, expr);
                    last_val = Value::Unit;
                }
                IrStmt::Sync(inner) => {
                    match self.execute_block(inner)? {
                        BlockFlow::Return(v) => return Ok(BlockFlow::Return(v)),
                        BlockFlow::Next(v) => last_val = v,
                    }
                }
                IrStmt::Assert { condition, message } => {
                    println!("  [VM-CONTRACT] Evaluando contrato...");
                    let val = eval_val!(self, condition);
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
        Ok(BlockFlow::Next(last_val))
    }

    fn eval_expr(&mut self, expr: &IrExpr) -> Result<BlockFlow, String> {
        match expr {
            IrExpr::Literal(Literal::Int(v)) => Ok(BlockFlow::Next(Value::Int(*v))),
            IrExpr::Literal(Literal::Float(v)) => Ok(BlockFlow::Next(Value::Float(*v))),
            IrExpr::Literal(Literal::Bool(v)) => Ok(BlockFlow::Next(Value::Bool(*v))),
            IrExpr::Literal(Literal::String(v)) => Ok(BlockFlow::Next(Value::String(v.clone()))),

            IrExpr::Var(name) => {
                let val = self.env.get(name).cloned().ok_or_else(|| format!("Variable no encontrada en VM: {}", name))?;
                Ok(BlockFlow::Next(val))
            }
            IrExpr::Move(name) => {
                println!("  [VM-MEM] Movimiento destructivo (Move in-place): {}", name);
                let val = self.env.remove(name).ok_or_else(|| format!("Variable vacía en Move: {}", name))?;
                Ok(BlockFlow::Next(val))
            }
            IrExpr::StructInit { name, fields } => {
                let mut eval_fields = HashMap::new();
                for (field_name, field_expr) in fields {
                    let val = eval_val!(self, field_expr);
                    eval_fields.insert(field_name.clone(), val);
                }
                Ok(BlockFlow::Next(Value::Struct {
                    name: name.clone(),
                    fields: eval_fields,
                }))
            }
            IrExpr::If { condition, then_branch, else_branch } => {
                let cond_val = eval_val!(self, condition);
                match cond_val {
                    Value::Bool(true) => self.execute_block(then_branch),
                    Value::Bool(false) => {
                        if let Some(else_b) = else_branch {
                            self.execute_block(else_b)
                        } else {
                            Ok(BlockFlow::Next(Value::Unit))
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
                    eval_args.push(eval_val!(self, arg));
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
                    return match result? {
                        BlockFlow::Next(v) | BlockFlow::Return(v) => Ok(BlockFlow::Next(v)),
                    };
                }

                // Fallback a funciones Nativas mockeadas
                let native_val = match func_name.as_str() {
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
                }?;
                Ok(BlockFlow::Next(native_val))
            }
            IrExpr::FieldAccess { base, field } => {
                let base_val = eval_val!(self, base);
                let val = match (base_val, field.as_str()) {
                    (Value::Tensor(v), "length") => Ok(Value::Int(v)),
                    (Value::Struct { name, fields }, f) => {
                        fields.get(f).cloned().ok_or_else(|| format!("Campo '{}' no existe en struct '{}'", f, name))
                    }
                    _ => Err(format!("Acceso a campo '{}' no soportado en este tipo", field)),
                }?;
                Ok(BlockFlow::Next(val))
            }
            IrExpr::Unary { op, operand } => {
                let val = eval_val!(self, operand);
                let res = match (op, val) {
                    (UnaryOp::Not, Value::Bool(b)) => Ok(Value::Bool(!b)),
                    (UnaryOp::Neg, Value::Int(i)) => Ok(Value::Int(-i)),
                    (UnaryOp::Neg, Value::Float(f)) => Ok(Value::Float(-f)),
                    _ => Err(format!("Operador unario {:?} no soportado para este valor", op)),
                }?;
                Ok(BlockFlow::Next(res))
            }
            IrExpr::Binary { op, left, right } => {
                let l_val = eval_val!(self, left);
                let r_val = eval_val!(self, right);

                let res = match (op, l_val, r_val) {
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
                }?;
                Ok(BlockFlow::Next(res))
            }
        }
    }
}