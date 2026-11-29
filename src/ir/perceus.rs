use crate::frontend::ast::LinearQualifier;
use crate::ir::*;
use std::collections::HashSet;

pub struct PerceusPass;

impl PerceusPass {
    pub fn transform_module(module: &mut IrModule) {
        for func in &mut module.functions {
            Self::transform_function(func);
        }
    }

    pub fn transform_function(func: &mut IrFunction) {
        let mut live_variables = HashSet::new();

        // Los parámetros "borrow" no se deben destruir al salir, los "unique" sí.
        let borrowed_params: HashSet<String> = func
            .params
            .iter()
            .filter(|p| matches!(p.qualifier, Some(LinearQualifier::Borrow)))
            .map(|p| p.name.clone())
            .collect();

        func.body = Self::transform_block(&func.body, &mut live_variables, &borrowed_params, None);
    }

    fn transform_block(
        stmts: &[IrStmt],
        live_vars: &mut HashSet<String>,
        borrowed: &HashSet<String>,
        loop_ctx: Option<(&HashSet<String>, &HashSet<String>)>,
    ) -> Vec<IrStmt> {
        let mut transformed = Vec::new();

        // BARRIDO INVERSO (Backward Analysis)
        for stmt in stmts.iter().rev() {
            match stmt {
                IrStmt::Return(opt_expr) => {
                    live_vars.clear();
                    if let Some(expr) = opt_expr {
                        let new_expr = Self::process_expr(expr, live_vars, borrowed, loop_ctx);
                        transformed.push(IrStmt::Return(Some(new_expr)));
                    } else {
                        transformed.push(IrStmt::Return(None));
                    }
                }
                IrStmt::Break => {
                    if let Some((_, exit_live)) = loop_ctx {
                        *live_vars = exit_live.clone();
                    }
                    transformed.push(IrStmt::Break);
                }
                IrStmt::Continue => {
                    if let Some((header_live, _)) = loop_ctx {
                        *live_vars = header_live.clone();
                    }
                    transformed.push(IrStmt::Continue);
                }
                IrStmt::Let { name, value } => {
                    let is_live_after = live_vars.remove(name);
                    let new_value = Self::process_expr(value, live_vars, borrowed, loop_ctx);

                    if !is_live_after && !borrowed.contains(name) {
                        transformed.push(IrStmt::Drop(name.clone()));
                    }

                    transformed.push(IrStmt::Let {
                        name: name.clone(),
                        value: new_value,
                    });
                }
                IrStmt::Assign { target, value } => {
                    let is_live_after = live_vars.remove(target);
                    let new_value = Self::process_expr(value, live_vars, borrowed, loop_ctx);

                    if !is_live_after && !borrowed.contains(target) {
                        transformed.push(IrStmt::Drop(target.clone()));
                    }

                    transformed.push(IrStmt::Assign {
                        target: target.clone(),
                        value: new_value,
                    });
                }
                IrStmt::While { condition, body } => {
                    // Punto fijo de liveness en la cabecera del bucle:
                    // Toda variable viva tras el bucle, leída en el cuerpo o en la condición
                    // debe permanecer viva entre iteraciones para evitar Move prematuros.
                    let loop_exit_live = live_vars.clone();
                    let mut loop_header_live = loop_exit_live.clone();
                    loop {
                        let prev_len = loop_header_live.len();

                        let mut body_live = loop_header_live.clone();
                        let _ = Self::transform_block(
                            body,
                            &mut body_live,
                            borrowed,
                            Some((&loop_header_live, &loop_exit_live)),
                        );

                        let mut cond_live = loop_header_live.clone();
                        cond_live.extend(body_live);
                        let _ = Self::process_expr(condition, &mut cond_live, borrowed, loop_ctx);

                        loop_header_live.extend(cond_live);
                        if loop_header_live.len() == prev_len {
                            break;
                        }
                    }

                    let mut body_live = loop_header_live.clone();
                    let new_body = Self::transform_block(
                        body,
                        &mut body_live,
                        borrowed,
                        Some((&loop_header_live, &loop_exit_live)),
                    );

                    let mut cond_live = loop_header_live.clone();
                    let new_condition =
                        Self::process_expr(condition, &mut cond_live, borrowed, loop_ctx);

                    transformed.push(IrStmt::While {
                        condition: new_condition,
                        body: new_body,
                    });

                    *live_vars = loop_header_live;
                }
                IrStmt::Expr(expr) => {
                    let new_expr = Self::process_expr(expr, live_vars, borrowed, loop_ctx);
                    transformed.push(IrStmt::Expr(new_expr));
                }
                IrStmt::Assert { condition, message } => {
                    let new_condition = Self::process_expr(condition, live_vars, borrowed, loop_ctx);

                    transformed.push(IrStmt::Assert {
                        condition: new_condition,
                        message: message.clone(),
                    });
                }
                IrStmt::Sync(inner_stmts) => {
                    let inner_transformed =
                        Self::transform_block(inner_stmts, live_vars, borrowed, loop_ctx);
                    transformed.push(IrStmt::Sync(inner_transformed));
                }
                IrStmt::Spawn(expr) => {
                    let new_expr = Self::process_expr(expr, live_vars, borrowed, loop_ctx);
                    transformed.push(IrStmt::Spawn(new_expr));
                }
                IrStmt::Dup(v) => transformed.push(IrStmt::Dup(v.clone())),
                IrStmt::Drop(v) => transformed.push(IrStmt::Drop(v.clone())),
            }
        }

        transformed.reverse();
        transformed
    }

    fn process_expr(
        expr: &IrExpr,
        live_vars: &mut HashSet<String>,
        borrowed: &HashSet<String>,
        loop_ctx: Option<(&HashSet<String>, &HashSet<String>)>,
    ) -> IrExpr {
        match expr {
            IrExpr::Var(name) => {
                if live_vars.contains(name) {
                    IrExpr::Var(name.clone())
                } else {
                    live_vars.insert(name.clone());
                    IrExpr::Move(name.clone())
                }
            }
            IrExpr::Call { callee, args } => {
                // Evaluamos argumentos de derecha a izquierda (orden inverso al de ejecución)
                let mut new_args: Vec<IrExpr> = args
                    .iter()
                    .rev()
                    .map(|a| Self::process_expr(a, live_vars, borrowed, loop_ctx))
                    .collect();
                new_args.reverse();

                // Las llamadas directas a funciones no consumen variables locales del entorno
                let new_callee = match &**callee {
                    IrExpr::Var(fn_name) => IrExpr::Var(fn_name.clone()),
                    other => Self::process_expr(other, live_vars, borrowed, loop_ctx),
                };

                IrExpr::Call {
                    callee: Box::new(new_callee),
                    args: new_args,
                }
            }
            IrExpr::FieldAccess { base, field } => IrExpr::FieldAccess {
                base: Box::new(Self::process_expr(base, live_vars, borrowed, loop_ctx)),
                field: field.clone(),
            },
            IrExpr::Binary { op, left, right } => {
                // Orden inverso al de ejecución: right se evalúa después que left
                let new_right = Self::process_expr(right, live_vars, borrowed, loop_ctx);
                let new_left = Self::process_expr(left, live_vars, borrowed, loop_ctx);
                IrExpr::Binary {
                    op: op.clone(),
                    left: Box::new(new_left),
                    right: Box::new(new_right),
                }
            }
            IrExpr::Unary { op, operand } => IrExpr::Unary {
                op: op.clone(),
                operand: Box::new(Self::process_expr(operand, live_vars, borrowed, loop_ctx)),
            },
            IrExpr::StructInit { name, fields } => {
                let mut new_fields: Vec<(String, IrExpr)> = fields
                    .iter()
                    .rev()
                    .map(|(k, v)| (k.clone(), Self::process_expr(v, live_vars, borrowed, loop_ctx)))
                    .collect();
                new_fields.reverse();
                IrExpr::StructInit {
                    name: name.clone(),
                    fields: new_fields,
                }
            }
            IrExpr::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let mut then_live = live_vars.clone();
                let new_then =
                    Self::transform_block(then_branch, &mut then_live, borrowed, loop_ctx);

                let (new_else, else_live) = if let Some(else_b) = else_branch {
                    let mut e_live = live_vars.clone();
                    let transformed_else =
                        Self::transform_block(else_b, &mut e_live, borrowed, loop_ctx);
                    (Some(transformed_else), e_live)
                } else {
                    (None, live_vars.clone())
                };

                let mut merged_after_branches = then_live;
                merged_after_branches.extend(else_live);

                let new_cond =
                    Self::process_expr(condition, &mut merged_after_branches, borrowed, loop_ctx);

                *live_vars = merged_after_branches;

                IrExpr::If {
                    condition: Box::new(new_cond),
                    then_branch: new_then,
                    else_branch: new_else,
                }
            }
            other => other.clone(),
        }
    }
}