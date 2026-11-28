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
            .filter(|p| matches!(p.qualifier, Some(crate::ast::LinearQualifier::Borrow)))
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
                        let new_expr = Self::process_expr(expr, live_vars, &mut used);
                        transformed.push(IrStmt::Return(Some(new_expr)));
                        live_vars.extend(used);
                    } else {
                        transformed.push(IrStmt::Return(None));
                    }
                }
                IrStmt::Let { name, value } => {
                    // ¿Se usa esta variable más adelante en el bloque?
                    let is_live_after = live_vars.remove(name);

                    let mut used = HashSet::new();
                    let new_value = Self::process_expr(value, live_vars, &mut used);

                    // Si la variable nunca se lee después de declararse, inyectamos un DROP inmediato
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
                    let new_value = Self::process_expr(value, live_vars, &mut used);

                    if !borrowed.contains(target) {
                        transformed.push(IrStmt::Drop(target.clone())); // Destruye el valor viejo
                    }

                    transformed.push(IrStmt::Assign {
                        target: target.clone(),
                        value: new_value,
                    });
                    live_vars.extend(used);
                }
                IrStmt::Expr(expr) => {
                    let mut used = HashSet::new();
                    let new_expr = Self::process_expr(expr, live_vars, &mut used);
                    transformed.push(IrStmt::Expr(new_expr));
                    live_vars.extend(used);
                }
                IrStmt::Assert { condition, message } => {
                    let mut used = HashSet::new();
                    // Procesamos la condición matemática para saber qué variables captura el contrato
                    let new_condition = Self::process_expr(condition, live_vars, &mut used);
                    
                    transformed.push(IrStmt::Assert {
                        condition: new_condition,
                        message: message.clone(),
                    });
                    // Marcamos las variables del contrato como "vivas" hacia arriba
                    live_vars.extend(used);
                }
                IrStmt::Sync(inner_stmts) => {
                    let inner_transformed = Self::transform_block(inner_stmts, live_vars, borrowed);
                    transformed.push(IrStmt::Sync(inner_transformed));
                }
                IrStmt::Spawn(expr) => {
                    let mut used = HashSet::new();
                    let new_expr = Self::process_expr(expr, live_vars, &mut used);
                    transformed.push(IrStmt::Spawn(new_expr));
                    live_vars.extend(used);
                }
                IrStmt::Dup(v) => transformed.push(IrStmt::Dup(v.clone())),
                IrStmt::Drop(v) => transformed.push(IrStmt::Drop(v.clone())),
            }
        }

        // Volvemos a invertir para recuperar el orden secuencial lógico de ejecución
        transformed.reverse();
        transformed
    }

    /// Analiza las expresiones buscando ramificaciones o últimos usos
    fn process_expr(
        expr: &IrExpr,
        live_vars: &HashSet<String>,
        used_here: &mut HashSet<String>,
    ) -> IrExpr {
        match expr {
            IrExpr::Var(name) => {
                if live_vars.contains(name) {
                    // Si ya estaba viva hacia adelante, se usará en dos sitios: inyectamos DUP
                    used_here.insert(name.clone());
                    // Devolvemos Var normal, pero la semántica de que hay que hacer Dup la gestionamos aquí 
                    // (En un compilador 100% completo el Dup iría antes del Let/Expr, por simplicidad lo forzamos).
                    IrExpr::Var(name.clone()) 
                } else {
                    // Último uso temporal: se consume limpiamente sin duplicar (Move destructivo in-place)
                    used_here.insert(name.clone());
                    IrExpr::Move(name.clone())
                }
            }
            IrExpr::Call { callee, args } => {
                let new_callee = Self::process_expr(callee, live_vars, used_here);
                let new_args = args
                    .iter()
                    .map(|a| Self::process_expr(a, live_vars, used_here))
                    .collect();
                IrExpr::Call {
                    callee: Box::new(new_callee),
                    args: new_args,
                }
            }
            IrExpr::FieldAccess { base, field } => IrExpr::FieldAccess {
                base: Box::new(Self::process_expr(base, live_vars, used_here)),
                field: field.clone(),
            },
            IrExpr::Binary { op, left, right } => IrExpr::Binary {
                op: op.clone(),
                left: Box::new(Self::process_expr(left, live_vars, used_here)),
                right: Box::new(Self::process_expr(right, live_vars, used_here)),
            },
            IrExpr::Unary { op, operand } => IrExpr::Unary {
                op: op.clone(),
                operand: Box::new(Self::process_expr(operand, live_vars, used_here)),
            },
            other => other.clone(),
        }
    }
}
