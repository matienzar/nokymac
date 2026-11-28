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

        func.body = Self::transform_block(&func.body, &mut live_variables, &borrowed_params);
    }

    fn transform_block(
        stmts: &[IrStmt],
        live_vars: &mut HashSet<String>,
        borrowed: &HashSet<String>,
    ) -> Vec<IrStmt> {
        let mut transformed = Vec::new();

        // BARRIDO INVERSO (Backward Analysis)
        for stmt in stmts.iter().rev() {
            match stmt {
                IrStmt::Return(opt_expr) => {
                    if let Some(expr) = opt_expr {
                        let mut used = HashSet::new();
                        let new_expr = Self::process_expr(expr, live_vars, borrowed, &mut used);
                        transformed.push(IrStmt::Return(Some(new_expr)));
                        live_vars.extend(used);
                    } else {
                        transformed.push(IrStmt::Return(None));
                    }
                }
                IrStmt::Let { name, value } => {
                    let is_live_after = live_vars.remove(name);

                    let mut used = HashSet::new();
                    let new_value = Self::process_expr(value, live_vars, borrowed, &mut used);

                    if !is_live_after && !borrowed.contains(name) {
                        transformed.push(IrStmt::Drop(name.clone()));
                    }

                    transformed.push(IrStmt::Let {
                        name: name.clone(),
                        value: new_value,
                    });

                    live_vars.extend(used);
                }
                IrStmt::Assign { target, value } => {
                    let mut used = HashSet::new();
                    let new_value = Self::process_expr(value, live_vars, borrowed, &mut used);

                    if !borrowed.contains(target) {
                        transformed.push(IrStmt::Drop(target.clone()));
                    }

                    transformed.push(IrStmt::Assign {
                        target: target.clone(),
                        value: new_value,
                    });
                    live_vars.extend(used);
                }
                IrStmt::Expr(expr) => {
                    let mut used = HashSet::new();
                    let new_expr = Self::process_expr(expr, live_vars, borrowed, &mut used);
                    transformed.push(IrStmt::Expr(new_expr));
                    live_vars.extend(used);
                }
                IrStmt::Assert { condition, message } => {
                    let mut used = HashSet::new();
                    let new_condition = Self::process_expr(condition, live_vars, borrowed, &mut used);

                    transformed.push(IrStmt::Assert {
                        condition: new_condition,
                        message: message.clone(),
                    });
                    live_vars.extend(used);
                }
                IrStmt::Sync(inner_stmts) => {
                    let inner_transformed = Self::transform_block(inner_stmts, live_vars, borrowed);
                    transformed.push(IrStmt::Sync(inner_transformed));
                }
                IrStmt::Spawn(expr) => {
                    let mut used = HashSet::new();
                    let new_expr = Self::process_expr(expr, live_vars, borrowed, &mut used);
                    transformed.push(IrStmt::Spawn(new_expr));
                    live_vars.extend(used);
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
        live_vars: &HashSet<String>,
        borrowed: &HashSet<String>,
        used_here: &mut HashSet<String>,
    ) -> IrExpr {
        match expr {
            IrExpr::Var(name) => {
                used_here.insert(name.clone());
                if live_vars.contains(name) {
                    IrExpr::Var(name.clone())
                } else {
                    IrExpr::Move(name.clone())
                }
            }
            IrExpr::Call { callee, args } => {
                let new_callee = Self::process_expr(callee, live_vars, borrowed, used_here);
                let new_args = args
                    .iter()
                    .map(|a| Self::process_expr(a, live_vars, borrowed, used_here))
                    .collect();
                IrExpr::Call {
                    callee: Box::new(new_callee),
                    args: new_args,
                }
            }
            IrExpr::FieldAccess { base, field } => IrExpr::FieldAccess {
                base: Box::new(Self::process_expr(base, live_vars, borrowed, used_here)),
                field: field.clone(),
            },
            IrExpr::Binary { op, left, right } => IrExpr::Binary {
                op: op.clone(),
                left: Box::new(Self::process_expr(left, live_vars, borrowed, used_here)),
                right: Box::new(Self::process_expr(right, live_vars, borrowed, used_here)),
            },
            IrExpr::Unary { op, operand } => IrExpr::Unary {
                op: op.clone(),
                operand: Box::new(Self::process_expr(operand, live_vars, borrowed, used_here)),
            },
            IrExpr::StructInit { name, fields } => IrExpr::StructInit {
                name: name.clone(),
                fields: fields
                    .iter()
                    .map(|(k, v)| (k.clone(), Self::process_expr(v, live_vars, borrowed, used_here)))
                    .collect(),
            },
            IrExpr::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let mut then_live = live_vars.clone();
                let new_then = Self::transform_block(then_branch, &mut then_live, borrowed);

                let (new_else, else_live) = if let Some(else_b) = else_branch {
                    let mut e_live = live_vars.clone();
                    let transformed_else = Self::transform_block(else_b, &mut e_live, borrowed);
                    (Some(transformed_else), e_live)
                } else {
                    (None, live_vars.clone())
                };

                let mut merged_after_branches = then_live;
                merged_after_branches.extend(else_live);

                let mut cond_used = HashSet::new();
                let new_cond =
                    Self::process_expr(condition, &merged_after_branches, borrowed, &mut cond_used);

                used_here.extend(merged_after_branches);
                used_here.extend(cond_used);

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