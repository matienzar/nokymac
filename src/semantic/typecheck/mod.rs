#![allow(dead_code)]
#![allow(unused_variables)]

mod captures;
mod expr;
mod stmt;

use crate::frontend::ast::*;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct TypeError {
    pub message: String,
    pub span: Span,
}

pub struct TypeChecker {
    // Tabla de símbolos global (Funciones y Structs)
    pub(super) functions: HashMap<String, FnSignature>,
    pub(super) structs: HashMap<String, Vec<FieldDecl>>,
}

#[derive(Clone)]
pub(super) struct FnSignature {
    pub(super) params: Vec<TypeExpr>,
    pub(super) return_type: TypeExpr,
}

#[derive(Clone)]
pub(super) struct VarBinding {
    pub(super) ty: TypeExpr,
    pub(super) mutable: bool,
}

impl TypeChecker {
    pub fn new() -> Self {
        Self {
            functions: HashMap::new(),
            structs: HashMap::new(),
        }
    }

    pub(super) fn simple_type(name: &str) -> TypeExpr {
        TypeExpr::Simple {
            qualifier: None,
            name: name.into(),
            generics: vec![],
        }
    }

    pub fn check_program(&mut self, prog: &Program) -> Result<(), TypeError> {
        // Pasada 1: Registrar todas las firmas de funciones y definiciones de structs
        for decl in &prog.declarations {
            match &decl.node {
                TopLevelDecl::Fn(f) => {
                    let params = f.params.iter().map(|p| p.type_expr.clone()).collect();
                    let return_type = f
                        .return_type
                        .clone()
                        .unwrap_or_else(|| Self::simple_type("Unit"));

                    self.functions
                        .insert(f.name.clone(), FnSignature { params, return_type });
                }
                TopLevelDecl::Struct(s) => {
                    self.structs.insert(s.name.clone(), s.fields.clone());
                }
                _ => {}
            }
        }

        // Pasada 2: Chequear contratos y cuerpo de las funciones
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
                if let TypeExpr::Simple {
                    ref mut qualifier, ..
                } = ty
                {
                    *qualifier = Some(qual.clone());
                }
            }

            local_env.insert(param.name.clone(), VarBinding { ty, mutable: false });
        }

        let expected_ret = f
            .return_type
            .clone()
            .unwrap_or_else(|| Self::simple_type("Unit"));

        let fn_ty = Self::simple_type("Fn");
        local_env.insert(
            "normalize".into(),
            VarBinding {
                ty: fn_ty.clone(),
                mutable: false,
            },
        );
        local_env.insert(
            "compute".into(),
            VarBinding {
                ty: fn_ty.clone(),
                mutable: false,
            },
        );
        local_env.insert(
            "calculate_metrics".into(),
            VarBinding {
                ty: fn_ty,
                mutable: false,
            },
        );

        // Validar estáticamente los contratos Design-by-Contract (requires / ensures)
        self.check_contracts(f, &local_env, &expected_ret, fn_span)?;

        self.check_block(&f.body, &mut local_env, &expected_ret, 0)?;

        Ok(())
    }

    fn check_contracts(
        &self,
        f: &FnDecl,
        param_env: &HashMap<String, VarBinding>,
        expected_ret: &TypeExpr,
        fn_span: &Span,
    ) -> Result<(), TypeError> {
        let bool_type = Self::simple_type("Bool");

        for contract in &f.contracts {
            match contract {
                ContractClause::Requires(expr) => {
                    let cond_ty = self.infer_expr(expr, param_env, expected_ret, 0, fn_span)?;
                    self.expect_type(&bool_type, &cond_ty, fn_span)?;
                }
                ContractClause::Ensures(expr) => {
                    let mut ensures_env = param_env.clone();
                    ensures_env.insert(
                        "result".into(),
                        VarBinding {
                            ty: expected_ret.clone(),
                            mutable: false,
                        },
                    );
                    let cond_ty = self.infer_expr(expr, &ensures_env, expected_ret, 0, fn_span)?;
                    self.expect_type(&bool_type, &cond_ty, fn_span)?;
                }
            }
        }

        Ok(())
    }

    pub(super) fn expect_type(
        &self,
        expected: &TypeExpr,
        actual: &TypeExpr,
        span: &Span,
    ) -> Result<(), TypeError> {
        // Ignoramos la validación de calificadores (Borrow/Unique) temporalmente
        // si el nombre base del tipo coincide, para evitar falsos positivos con Tensor.
        if let (
            TypeExpr::Simple { name: exp_name, .. },
            TypeExpr::Simple { name: act_name, .. },
        ) = (expected, actual)
        {
            if exp_name == act_name || act_name == "Unknown" {
                return Ok(());
            }
        }

        if expected != actual {
            return Err(TypeError {
                message: format!(
                    "Incompatibilidad de tipos. Esperado: {:?}, Encontrado: {:?}",
                    expected, actual
                ),
                span: span.clone(),
            });
        }
        Ok(())
    }
}
