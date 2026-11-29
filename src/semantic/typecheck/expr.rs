use super::{TypeChecker, TypeError, VarBinding};
use crate::frontend::ast::*;
use std::collections::HashMap;

impl TypeChecker {
    pub(super) fn infer_expr(
        &self,
        expr: &Expr,
        env: &HashMap<String, VarBinding>,
        fn_return_type: &TypeExpr,
        loop_depth: usize,
        span: &Span,
    ) -> Result<TypeExpr, TypeError> {
        match expr {
            Expr::Literal(Literal::Int(_)) => Ok(Self::simple_type("Int")),
            Expr::Literal(Literal::Float(_)) => Ok(Self::simple_type("Float")),
            Expr::Literal(Literal::Bool(_)) => Ok(Self::simple_type("Bool")),
            Expr::Literal(Literal::String(_)) => Ok(Self::simple_type("String")),

            Expr::Variable(name) => env.get(name).map(|b| b.ty.clone()).ok_or_else(|| TypeError {
                message: format!("Variable no declarada: '{}'", name),
                span: span.clone(),
            }),

            Expr::FieldAccess { base, field } => {
                let base_type = self.infer_expr(base, env, fn_return_type, loop_depth, span)?;
                match base_type {
                    TypeExpr::Simple {
                        name: struct_name, ..
                    } => {
                        if (struct_name == "Tensor"
                            || struct_name == "String"
                            || struct_name == "List")
                            && field == "length"
                        {
                            return Ok(Self::simple_type("Int"));
                        }

                        let fields = self.structs.get(&struct_name).ok_or_else(|| TypeError {
                            message: format!(
                                "El tipo '{}' no es un struct con campos conocidos",
                                struct_name
                            ),
                            span: span.clone(),
                        })?;
                        let field_decl = fields.iter().find(|f| &f.name == field).ok_or_else(|| {
                            TypeError {
                                message: format!(
                                    "El campo '{}' no existe en el struct '{}'",
                                    field, struct_name
                                ),
                                span: span.clone(),
                            }
                        })?;
                        Ok(field_decl.type_expr.clone())
                    }
                    _ => Err(TypeError {
                        message: format!(
                            "No se puede acceder al campo '{}' en el tipo {:?}",
                            field, base_type
                        ),
                        span: span.clone(),
                    }),
                }
            }

            Expr::ListLiteral(elements) => {
                if elements.is_empty() {
                    return Ok(TypeExpr::Simple {
                        qualifier: None,
                        name: "List".into(),
                        generics: vec![Self::simple_type("Unknown")],
                    });
                }

                let first_ty =
                    self.infer_expr(&elements[0], env, fn_return_type, loop_depth, span)?;
                for elem in &elements[1..] {
                    let elem_ty = self.infer_expr(elem, env, fn_return_type, loop_depth, span)?;
                    self.expect_type(&first_ty, &elem_ty, span)?;
                }

                Ok(TypeExpr::Simple {
                    qualifier: None,
                    name: "List".into(),
                    generics: vec![first_ty],
                })
            }

            Expr::Index { base, index } => {
                let base_ty = self.infer_expr(base, env, fn_return_type, loop_depth, span)?;
                let index_ty = self.infer_expr(index, env, fn_return_type, loop_depth, span)?;
                self.expect_type(&Self::simple_type("Int"), &index_ty, span)?;

                match base_ty {
                    TypeExpr::Simple {
                        name, generics, ..
                    } if name == "List" => {
                        Ok(generics
                            .into_iter()
                            .next()
                            .unwrap_or_else(|| Self::simple_type("Unknown")))
                    }
                    other => Err(TypeError {
                        message: format!("Solo se puede indexar sobre List[T], encontrado {:?}", other),
                        span: span.clone(),
                    }),
                }
            }

            Expr::Path {
                type_name,
                member,
                args,
            } => {
                let variants = self.enums.get(type_name).ok_or_else(|| TypeError {
                    message: format!("Tipo suma (ADT) no declarado: '{}'", type_name),
                    span: span.clone(),
                })?;

                let variant = variants.iter().find(|v| &v.name == member).ok_or_else(|| {
                    TypeError {
                        message: format!(
                            "La variante '{}' no existe en el tipo suma '{}'",
                            member, type_name
                        ),
                        span: span.clone(),
                    }
                })?;

                let empty_args = Vec::new();
                let provided = args.as_ref().unwrap_or(&empty_args);

                if provided.len() != variant.parameters.len() {
                    return Err(TypeError {
                        message: format!(
                            "La variante '{}::{}' espera {} argumentos, pero se pasaron {}",
                            type_name,
                            member,
                            variant.parameters.len(),
                            provided.len()
                        ),
                        span: span.clone(),
                    });
                }

                for (arg_expr, expected_ty) in provided.iter().zip(&variant.parameters) {
                    let arg_ty =
                        self.infer_expr(arg_expr, env, fn_return_type, loop_depth, span)?;
                    self.expect_type(expected_ty, &arg_ty, span)?;
                }

                Ok(Self::simple_type(type_name))
            }

            Expr::Block(block) => {
                let mut block_env = env.clone();
                self.check_block(block, &mut block_env, fn_return_type, loop_depth)
            }

            Expr::Match { target, arms } => {
                self.check_match(target, arms, env, fn_return_type, loop_depth, span)
            }

            Expr::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let cond_type =
                    self.infer_expr(condition, env, fn_return_type, loop_depth, span)?;
                self.expect_type(&Self::simple_type("Bool"), &cond_type, span)?;

                let mut then_env = env.clone();
                let then_type =
                    self.check_block(then_branch, &mut then_env, fn_return_type, loop_depth)?;

                if let Some(else_b) = else_branch {
                    let mut else_env = env.clone();
                    let else_type =
                        self.check_block(else_b, &mut else_env, fn_return_type, loop_depth)?;

                    let then_div = Self::block_diverges(then_branch);
                    let else_div = Self::block_diverges(else_b);

                    if !then_div && !else_div {
                        self.expect_type(&then_type, &else_type, span)?;
                    }

                    if then_div && !else_div {
                        Ok(else_type)
                    } else {
                        Ok(then_type)
                    }
                } else {
                    Ok(Self::simple_type("Unit"))
                }
            }

            Expr::Unary { op, operand } => {
                let op_type = self.infer_expr(operand, env, fn_return_type, loop_depth, span)?;
                match op {
                    UnaryOp::Not => {
                        let bool_type = Self::simple_type("Bool");
                        self.expect_type(&bool_type, &op_type, span)?;
                        Ok(bool_type)
                    }
                    UnaryOp::Neg => match &op_type {
                        TypeExpr::Simple { name, .. } if name == "Int" || name == "Float" => {
                            Ok(op_type)
                        }
                        _ => Err(TypeError {
                            message: format!(
                                "El operador unario '-' solo aplica a Int o Float, encontrado {:?}",
                                op_type
                            ),
                            span: span.clone(),
                        }),
                    },
                }
            }

            Expr::Binary { op, left, right } => {
                let left_type = self.infer_expr(left, env, fn_return_type, loop_depth, span)?;
                let right_type = self.infer_expr(right, env, fn_return_type, loop_depth, span)?;
                self.expect_type(&left_type, &right_type, span)?;

                let type_name = match &left_type {
                    TypeExpr::Simple { name, .. } => name.as_str(),
                    _ => "Complex",
                };

                match op {
                    BinaryOp::Add => match type_name {
                        "Int" | "Float" | "String" => Ok(left_type),
                        _ => Err(TypeError {
                            message: format!(
                                "El operador '+' no está soportado para el tipo '{}'",
                                type_name
                            ),
                            span: span.clone(),
                        }),
                    },
                    BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div => match type_name {
                        "Int" | "Float" => Ok(left_type),
                        _ => Err(TypeError {
                            message: format!(
                                "El operador aritmético {:?} solo aplica a Int o Float, encontrado '{}'",
                                op, type_name
                            ),
                            span: span.clone(),
                        }),
                    },
                    BinaryOp::Mod => match type_name {
                        "Int" => Ok(left_type),
                        _ => Err(TypeError {
                            message: format!(
                                "El operador módulo '%' solo aplica a Int, encontrado '{}'",
                                type_name
                            ),
                            span: span.clone(),
                        }),
                    },
                    BinaryOp::Lt | BinaryOp::Lte | BinaryOp::Gt | BinaryOp::Gte => {
                        match type_name {
                            "Int" | "Float" => Ok(Self::simple_type("Bool")),
                            _ => Err(TypeError {
                                message: format!(
                                    "El operador de orden {:?} solo aplica a Int o Float, encontrado '{}'",
                                    op, type_name
                                ),
                                span: span.clone(),
                            }),
                        }
                    }
                    BinaryOp::Eq | BinaryOp::Neq => match type_name {
                        "Int" | "Float" | "Bool" | "String" => Ok(Self::simple_type("Bool")),
                        _ => Err(TypeError {
                            message: format!(
                                "El operador de igualdad {:?} no está soportado para el tipo '{}'",
                                op, type_name
                            ),
                            span: span.clone(),
                        }),
                    },
                    BinaryOp::And | BinaryOp::Or => match type_name {
                        "Bool" => Ok(Self::simple_type("Bool")),
                        _ => Err(TypeError {
                            message: format!(
                                "El operador lógico {:?} solo aplica a Bool, encontrado '{}'",
                                op, type_name
                            ),
                            span: span.clone(),
                        }),
                    },
                }
            }

            Expr::StructInit { name, fields } => {
                let expected_fields = self.structs.get(name).ok_or_else(|| TypeError {
                    message: format!("Struct no declarado: '{}'", name),
                    span: span.clone(),
                })?;

                let mut seen_fields = HashMap::new();
                for (field_name, field_expr) in fields {
                    let expected_field = expected_fields
                        .iter()
                        .find(|f| &f.name == field_name)
                        .ok_or_else(|| TypeError {
                            message: format!(
                                "El campo '{}' no existe en el struct '{}'",
                                field_name, name
                            ),
                            span: span.clone(),
                        })?;

                    if seen_fields.contains_key(field_name) {
                        return Err(TypeError {
                            message: format!(
                                "Campo duplicado '{}' en inicialización de '{}'",
                                field_name, name
                            ),
                            span: span.clone(),
                        });
                    }

                    let actual_field_type =
                        self.infer_expr(field_expr, env, fn_return_type, loop_depth, span)?;
                    self.expect_type(&expected_field.type_expr, &actual_field_type, span)?;
                    seen_fields.insert(field_name.clone(), true);
                }

                for expected_field in expected_fields {
                    if !seen_fields.contains_key(&expected_field.name) {
                        return Err(TypeError {
                            message: format!(
                                "Falta el campo obligatorio '{}' al inicializar '{}'",
                                expected_field.name, name
                            ),
                            span: span.clone(),
                        });
                    }
                }

                Ok(Self::simple_type(name))
            }

            Expr::Pipeline { left: _, right: _ } => Ok(TypeExpr::Simple {
                qualifier: Some(LinearQualifier::Unique),
                name: "Tensor".into(),
                generics: vec![],
            }),

            Expr::Call { callee, args } => {
                // Método mutable List.push(valor)
                if let Expr::FieldAccess { base, field } = &**callee {
                    if field == "push" {
                        let var_name = match &**base {
                            Expr::Variable(n) => n,
                            _ => {
                                return Err(TypeError {
                                    message: "'.push()' solo puede invocarse sobre una variable List mutable.".into(),
                                    span: span.clone(),
                                })
                            }
                        };
                        let binding = env.get(var_name).ok_or_else(|| TypeError {
                            message: format!("Variable no declarada: '{}'", var_name),
                            span: span.clone(),
                        })?;
                        if !binding.mutable {
                            return Err(TypeError {
                                message: format!(
                                    "Error de inmutabilidad: no se puede invocar '.push()' sobre la lista inmutable '{}'. Declárala con 'let mut {}'.",
                                    var_name, var_name
                                ),
                                span: span.clone(),
                            });
                        }
                        let elem_ty = match &binding.ty {
                            TypeExpr::Simple { name, generics, .. } if name == "List" => generics
                                .first()
                                .cloned()
                                .unwrap_or_else(|| Self::simple_type("Unknown")),
                            other => {
                                return Err(TypeError {
                                    message: format!(
                                        "'.push()' solo aplica a List[T], encontrado {:?}",
                                        other
                                    ),
                                    span: span.clone(),
                                })
                            }
                        };
                        if args.len() != 1 {
                            return Err(TypeError {
                                message: format!(
                                    "'.push()' espera exactamente 1 argumento, se pasaron {}",
                                    args.len()
                                ),
                                span: span.clone(),
                            });
                        }
                        let arg_ty =
                            self.infer_expr(&args[0], env, fn_return_type, loop_depth, span)?;
                        self.expect_type(&elem_ty, &arg_ty, span)?;
                        return Ok(Self::simple_type("Unit"));
                    }
                }

                if let Expr::Variable(func_name) = &**callee {
                    if let Some(signature) = self.functions.get(func_name) {
                        if args.len() != signature.params.len() {
                            return Err(TypeError {
                                message: format!(
                                    "La función '{}' espera {} argumentos, pero se pasaron {}",
                                    func_name,
                                    signature.params.len(),
                                    args.len()
                                ),
                                span: span.clone(),
                            });
                        }
                        for (arg_expr, expected_type) in args.iter().zip(&signature.params) {
                            let arg_type =
                                self.infer_expr(arg_expr, env, fn_return_type, loop_depth, span)?;
                            self.expect_type(expected_type, &arg_type, span)?;
                        }
                        return Ok(signature.return_type.clone());
                    }
                }

                // Fallback temporal para funciones nativas (normalize, compute)
                Ok(TypeExpr::Simple {
                    qualifier: Some(LinearQualifier::Unique),
                    name: "Tensor".into(),
                    generics: vec![],
                })
            }
        }
    }
}
