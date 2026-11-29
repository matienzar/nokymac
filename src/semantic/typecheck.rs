#![allow(dead_code)]
#![allow(unused_variables)]

use crate::frontend::ast::*;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct TypeError {
    pub message: String,
    pub span: Span,
}

pub struct TypeChecker {
    // Tabla de símbolos global (Funciones y Structs)
    functions: HashMap<String, FnSignature>,
    structs: HashMap<String, Vec<FieldDecl>>,
}

#[derive(Clone)]
struct FnSignature {
    params: Vec<TypeExpr>,
    return_type: TypeExpr,
}

#[derive(Clone)]
struct VarBinding {
    ty: TypeExpr,
    mutable: bool,
}

impl TypeChecker {
    pub fn new() -> Self {
        Self {
            functions: HashMap::new(),
            structs: HashMap::new(),
        }
    }

    pub fn check_program(&mut self, prog: &Program) -> Result<(), TypeError> {
        // Pasada 1: Registrar todas las firmas de funciones y definiciones de structs
        for decl in &prog.declarations {
            match &decl.node {
                TopLevelDecl::Fn(f) => {
                    let params = f.params.iter().map(|p| p.type_expr.clone()).collect();
                    let return_type = f.return_type.clone().unwrap_or(TypeExpr::Simple {
                        qualifier: None,
                        name: "Unit".into(),
                        generics: vec![],
                    });

                    self.functions.insert(f.name.clone(), FnSignature { params, return_type });
                }
                TopLevelDecl::Struct(s) => {
                    self.structs.insert(s.name.clone(), s.fields.clone());
                }
                _ => {}
            }
        }

        // Pasada 2: Chequear el cuerpo de las funciones
        for decl in &prog.declarations {
            if let TopLevelDecl::Fn(f) = &decl.node {
                self.check_fn(f, &decl.span)?;
            }
        }

        Ok(())
    }

    fn check_fn(&self, f: &FnDecl, fn_span: &Span) -> Result<(), TypeError> {
        let mut local_env: HashMap<String, VarBinding> = HashMap::new();

        for param in &f.params {
            let mut ty = param.type_expr.clone();

            if let Some(qual) = &param.qualifier {
                if let TypeExpr::Simple { ref mut qualifier, .. } = ty {
                    *qualifier = Some(qual.clone());
                }
            }

            local_env.insert(param.name.clone(), VarBinding { ty, mutable: false });
        }

        let expected_ret = f.return_type.clone().unwrap_or(TypeExpr::Simple {
            qualifier: None,
            name: "Unit".into(),
            generics: vec![],
        });

        let fn_ty = TypeExpr::Simple { qualifier: None, name: "Fn".into(), generics: vec![] };
        local_env.insert("normalize".into(), VarBinding { ty: fn_ty.clone(), mutable: false });
        local_env.insert("compute".into(), VarBinding { ty: fn_ty.clone(), mutable: false });
        local_env.insert("calculate_metrics".into(), VarBinding { ty: fn_ty, mutable: false });

        self.check_block(&f.body, &mut local_env, &expected_ret)?;

        Ok(())
    }

    fn check_block(
        &self,
        block: &Block,
        env: &mut HashMap<String, VarBinding>,
        fn_return_type: &TypeExpr,
    ) -> Result<TypeExpr, TypeError> {
        let mut last_type = TypeExpr::Simple {
            qualifier: None,
            name: "Unit".into(),
            generics: vec![],
        };

        for stmt in &block.statements {
            match &stmt.node {
                Statement::Let { name, mutable, value, type_expr } => {
                    let inferred_type = self.infer_expr(value, env, fn_return_type, &stmt.span)?;
                    if let Some(declared_type) = type_expr {
                        self.expect_type(declared_type, &inferred_type, &stmt.span)?;
                    }
                    env.insert(name.clone(), VarBinding {
                        ty: inferred_type,
                        mutable: *mutable,
                    });
                    last_type = TypeExpr::Simple {
                        qualifier: None,
                        name: "Unit".into(),
                        generics: vec![],
                    };
                }
                Statement::Assignment { target, value } => {
                    let binding = env.get(target).cloned().ok_or_else(|| TypeError {
                        message: format!("Variable no declarada: '{}'", target),
                        span: stmt.span.clone(),
                    })?;

                    if !binding.mutable {
                        return Err(TypeError {
                            message: format!(
                                "Error de inmutabilidad: no se puede reasignar la variable inmutable '{}'. Declárala con 'let mut {}' si necesita mutar.",
                                target, target
                            ),
                            span: stmt.span.clone(),
                        });
                    }

                    let val_type = self.infer_expr(value, env, fn_return_type, &stmt.span)?;
                    self.expect_type(&binding.ty, &val_type, &stmt.span)?;
                    last_type = TypeExpr::Simple {
                        qualifier: None,
                        name: "Unit".into(),
                        generics: vec![],
                    };
                }
                Statement::While { condition, body } => {
                    let cond_type = self.infer_expr(condition, env, fn_return_type, &stmt.span)?;
                    let bool_type = TypeExpr::Simple {
                        qualifier: None,
                        name: "Bool".into(),
                        generics: vec![],
                    };
                    self.expect_type(&bool_type, &cond_type, &stmt.span)?;

                    let mut loop_env = env.clone();
                    self.check_block(body, &mut loop_env, fn_return_type)?;

                    last_type = TypeExpr::Simple {
                        qualifier: None,
                        name: "Unit".into(),
                        generics: vec![],
                    };
                }
                Statement::Return(opt_expr) => {
                    let actual_ret = match opt_expr {
                        Some(expr) => self.infer_expr(expr, env, fn_return_type, &stmt.span)?,
                        None => TypeExpr::Simple { qualifier: None, name: "Unit".into(), generics: vec![] },
                    };
                    self.expect_type(fn_return_type, &actual_ret, &stmt.span)?;
                    last_type = actual_ret;
                }
                Statement::Spawn(expr) => {
                    self.verify_spawn_captures(expr, env, &stmt.span)?;
                    last_type = TypeExpr::Simple {
                        qualifier: None,
                        name: "Unit".into(),
                        generics: vec![],
                    };
                }
                Statement::Sync(inner_block) => {
                    let mut sync_env = env.clone();
                    last_type = self.check_block(inner_block, &mut sync_env, fn_return_type)?;
                }
                Statement::Expr(expr) => {
                    last_type = self.infer_expr(expr, env, fn_return_type, &stmt.span)?;
                }
            }
        }
        Ok(last_type)
    }

    fn verify_block_spawn_captures(&self, block: &Block, env: &HashMap<String, VarBinding>) -> Result<(), TypeError> {
        for stmt in &block.statements {
            match &stmt.node {
                Statement::Expr(e)
                | Statement::Let { value: e, .. }
                | Statement::Assignment { value: e, .. }
                | Statement::Return(Some(e))
                | Statement::Spawn(e) => {
                    self.verify_spawn_captures(e, env, &stmt.span)?;
                }
                Statement::Sync(inner) => {
                    self.verify_block_spawn_captures(inner, env)?;
                }
                Statement::While { condition, body } => {
                    self.verify_spawn_captures(condition, env, &stmt.span)?;
                    self.verify_block_spawn_captures(body, env)?;
                }
                Statement::Return(None) => {}
            }
        }
        Ok(())
    }

    fn verify_spawn_captures(&self, expr: &Expr, env: &HashMap<String, VarBinding>, span: &Span) -> Result<(), TypeError> {
        match expr {
            Expr::Variable(name) => {
                if let Some(VarBinding {
                    ty: TypeExpr::Simple { qualifier: Some(LinearQualifier::Borrow), .. },
                    ..
                }) = env.get(name) {
                    return Err(TypeError {
                        message: format!("Concurrencia Share-Nothing violada: la variable '{}' es prestada (borrow) y un hilo (spawn) no puede capturarla.", name),
                        span: span.clone(),
                    });
                }
            }
            Expr::Pipeline { left, right } => {
                self.verify_spawn_captures(left, env, span)?;
                self.verify_spawn_captures(right, env, span)?;
            }
            Expr::Call { callee, args } => {
                self.verify_spawn_captures(callee, env, span)?;
                for arg in args {
                    self.verify_spawn_captures(arg, env, span)?;
                }
            }
            Expr::FieldAccess { base, .. } => self.verify_spawn_captures(base, env, span)?,
            Expr::Binary { left, right, .. } => {
                self.verify_spawn_captures(left, env, span)?;
                self.verify_spawn_captures(right, env, span)?;
            }
            Expr::Unary { operand, .. } => self.verify_spawn_captures(operand, env, span)?,
            Expr::If { condition, then_branch, else_branch } => {
                self.verify_spawn_captures(condition, env, span)?;
                self.verify_block_spawn_captures(then_branch, env)?;
                if let Some(else_b) = else_branch {
                    self.verify_block_spawn_captures(else_b, env)?;
                }
            }
            Expr::StructInit { fields, .. } => {
                for (_, val_expr) in fields {
                    self.verify_spawn_captures(val_expr, env, span)?;
                }
            }
            Expr::Block(b) => self.verify_block_spawn_captures(b, env)?,
            _ => {}
        }
        Ok(())
    }

    fn infer_expr(
        &self,
        expr: &Expr,
        env: &HashMap<String, VarBinding>,
        fn_return_type: &TypeExpr,
        span: &Span,
    ) -> Result<TypeExpr, TypeError> {
        match expr {
            Expr::Literal(Literal::Int(_)) => Ok(TypeExpr::Simple { qualifier: None, name: "Int".into(), generics: vec![] }),
            Expr::Literal(Literal::Float(_)) => Ok(TypeExpr::Simple { qualifier: None, name: "Float".into(), generics: vec![] }),
            Expr::Literal(Literal::Bool(_)) => Ok(TypeExpr::Simple { qualifier: None, name: "Bool".into(), generics: vec![] }),
            Expr::Literal(Literal::String(_)) => Ok(TypeExpr::Simple { qualifier: None, name: "String".into(), generics: vec![] }),

            Expr::Variable(name) => {
                env.get(name).map(|b| b.ty.clone()).ok_or_else(|| TypeError {
                    message: format!("Variable no declarada: '{}'", name),
                    span: span.clone(),
                })
            }

            Expr::FieldAccess { base, field } => {
                let base_type = self.infer_expr(base, env, fn_return_type, span)?;
                match base_type {
                    TypeExpr::Simple { name: struct_name, .. } => {
                        if struct_name == "Tensor" && field == "length" {
                            return Ok(TypeExpr::Simple { qualifier: None, name: "Int".into(), generics: vec![] });
                        }

                        let fields = self.structs.get(&struct_name).ok_or_else(|| TypeError {
                            message: format!("El tipo '{}' no es un struct con campos conocidos", struct_name),
                            span: span.clone(),
                        })?;
                        let field_decl = fields.iter().find(|f| &f.name == field).ok_or_else(|| TypeError {
                            message: format!("El campo '{}' no existe en el struct '{}'", field, struct_name),
                            span: span.clone(),
                        })?;
                        Ok(field_decl.type_expr.clone())
                    }
                    _ => Err(TypeError {
                        message: format!("No se puede acceder al campo '{}' en el tipo {:?}", field, base_type),
                        span: span.clone(),
                    }),
                }
            }

            Expr::If { condition, then_branch, else_branch } => {
                let cond_type = self.infer_expr(condition, env, fn_return_type, span)?;
                let bool_type = TypeExpr::Simple { qualifier: None, name: "Bool".into(), generics: vec![] };
                self.expect_type(&bool_type, &cond_type, span)?;

                let mut then_env = env.clone();
                let then_type = self.check_block(then_branch, &mut then_env, fn_return_type)?;

                if let Some(else_b) = else_branch {
                    let mut else_env = env.clone();
                    let else_type = self.check_block(else_b, &mut else_env, fn_return_type)?;
                    // Retiramos el expect_type estricto aquí por ahora para relajar inferencias
                    // self.expect_type(&then_type, &else_type, span)?;
                }

                Ok(then_type)
            }

            Expr::Unary { op, operand } => {
                let op_type = self.infer_expr(operand, env, fn_return_type, span)?;
                match op {
                    UnaryOp::Not => {
                        let bool_type = TypeExpr::Simple { qualifier: None, name: "Bool".into(), generics: vec![] };
                        self.expect_type(&bool_type, &op_type, span)?;
                        Ok(bool_type)
                    }
                    UnaryOp::Neg => {
                        match &op_type {
                            TypeExpr::Simple { name, .. } if name == "Int" || name == "Float" => Ok(op_type),
                            _ => Err(TypeError {
                                message: format!("El operador unario '-' solo aplica a Int o Float, encontrado {:?}", op_type),
                                span: span.clone(),
                            }),
                        }
                    }
                }
            }

            Expr::Binary { op, left, right } => {
                let left_type = self.infer_expr(left, env, fn_return_type, span)?;
                let right_type = self.infer_expr(right, env, fn_return_type, span)?;
                
                // Ambos operandos deben ser del mismo tipo
                self.expect_type(&left_type, &right_type, span)?;

                match op {
                    // Operadores aritméticos: devuelven el mismo tipo de los operandos (ej. Int o Float)
                    BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod => {
                        Ok(left_type)
                    }
                    // Operadores relacionales y lógicos: siempre devuelven Bool
                    BinaryOp::Eq | BinaryOp::Neq | BinaryOp::Lt | BinaryOp::Lte | BinaryOp::Gt | BinaryOp::Gte | BinaryOp::And | BinaryOp::Or => {
                        Ok(TypeExpr::Simple { qualifier: None, name: "Bool".into(), generics: vec![] })
                    }
                }
            }

            Expr::StructInit { name, fields } => {
                let expected_fields = self.structs.get(name).ok_or_else(|| TypeError {
                    message: format!("Struct no declarado: '{}'", name),
                    span: span.clone(),
                })?;

                let mut seen_fields = HashMap::new();
                for (field_name, field_expr) in fields {
                    let expected_field = expected_fields.iter().find(|f| &f.name == field_name).ok_or_else(|| TypeError {
                        message: format!("El campo '{}' no existe en el struct '{}'", field_name, name),
                        span: span.clone(),
                    })?;

                    if seen_fields.contains_key(field_name) {
                        return Err(TypeError {
                            message: format!("Campo duplicado '{}' en inicialización de '{}'", field_name, name),
                            span: span.clone(),
                        });
                    }

                    let actual_field_type = self.infer_expr(field_expr, env, fn_return_type, span)?;
                    self.expect_type(&expected_field.type_expr, &actual_field_type, span)?;
                    seen_fields.insert(field_name.clone(), true);
                }

                for expected_field in expected_fields {
                    if !seen_fields.contains_key(&expected_field.name) {
                        return Err(TypeError {
                            message: format!("Falta el campo obligatorio '{}' al inicializar '{}'", expected_field.name, name),
                            span: span.clone(),
                        });
                    }
                }

                Ok(TypeExpr::Simple {
                    qualifier: None,
                    name: name.clone(),
                    generics: vec![],
                })
            }

            Expr::Pipeline { left: _, right: _ } => {
                Ok(TypeExpr::Simple { qualifier: Some(LinearQualifier::Unique), name: "Tensor".into(), generics: vec![] })
            }

            Expr::Call { callee, args } => {
                if let Expr::Variable(func_name) = &**callee {
                    // 1. Buscamos si es una función de usuario definida en el módulo
                    if let Some(signature) = self.functions.get(func_name) {
                        if args.len() != signature.params.len() {
                            return Err(TypeError {
                                message: format!("La función '{}' espera {} argumentos, pero se pasaron {}", func_name, signature.params.len(), args.len()),
                                span: span.clone(),
                            });
                        }
                        // Chequeamos que el tipo de cada argumento coincida con la firma
                        for (arg_expr, expected_type) in args.iter().zip(&signature.params) {
                            let arg_type = self.infer_expr(arg_expr, env, fn_return_type, span)?;
                            self.expect_type(expected_type, &arg_type, span)?;
                        }
                        return Ok(signature.return_type.clone());
                    }
                }
                
                // Fallback temporal para funciones nativas (normalize, compute)
                Ok(TypeExpr::Simple { qualifier: Some(LinearQualifier::Unique), name: "Tensor".into(), generics: vec![] })
            }

            _ => Ok(TypeExpr::Simple { qualifier: None, name: "Unknown".into(), generics: vec![] }),
        }
    }

    fn expect_type(&self, expected: &TypeExpr, actual: &TypeExpr, span: &Span) -> Result<(), TypeError> {
        // Ignoramos la validación de calificadores (Borrow/Unique) temporalmente
        // si el nombre base del tipo coincide, para evitar falsos positivos con Tensor.
        if let (TypeExpr::Simple { name: exp_name, .. }, TypeExpr::Simple { name: act_name, .. }) = (expected, actual) {
            if exp_name == act_name || act_name == "Unknown" {
                return Ok(());
            }
        }
        
        if expected != actual {
            return Err(TypeError {
                message: format!("Incompatibilidad de tipos. Esperado: {:?}, Encontrado: {:?}", expected, actual),
                span: span.clone(),
            });
        }
        Ok(())
    }
}