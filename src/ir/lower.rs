use crate::frontend::ast::*;
use crate::ir::*;
use std::collections::HashSet;

pub struct LoweringContext {
    unit_variants: HashSet<String>,
}

impl LoweringContext {
    pub fn new() -> Self {
        Self {
            unit_variants: HashSet::new(),
        }
    }

    pub fn lower_program(&mut self, prog: &Program) -> IrModule {
        // Recolectar nombres de variantes unitarias de Tipos Suma para desambiguar patrones
        for decl in &prog.declarations {
            if let TopLevelDecl::Type(t) = &decl.node {
                if let TypeExpr::Sum(variants) = &t.type_expr {
                    for v in variants {
                        if v.parameters.is_empty() {
                            self.unit_variants.insert(v.name.clone());
                        }
                    }
                }
            }
        }

        let mut functions = Vec::new();
        let mut types = Vec::new();

        for decl in &prog.declarations {
            match &decl.node {
                TopLevelDecl::Fn(f) => functions.push(self.lower_fn(f, false)),
                TopLevelDecl::Task(t) => functions.push(self.lower_task(t)),
                TopLevelDecl::Type(t) => types.push(self.lower_type_decl(t)),
                TopLevelDecl::Struct(_s) => {}
            }
        }

        IrModule { functions, types }
    }

    fn lower_fn(&mut self, f: &FnDecl, is_task: bool) -> IrFunction {
        let params = f.params.iter().map(|p| IrParam {
            name: p.name.clone(),
            ty: IrType::Named("Unknown".into()),
            qualifier: p.qualifier.clone(),
        }).collect();

        let mut ir_body = self.lower_block(&f.body);

        let ensures_exprs: Vec<IrExpr> = f.contracts.iter().filter_map(|c| match c {
            ContractClause::Ensures(expr) => Some(self.lower_expr(expr)),
            ContractClause::Requires(_) => None,
        }).collect();

        if !ensures_exprs.is_empty() {
            ir_body = Self::inject_ensures_block(ir_body, &ensures_exprs, &f.name);

            // Si la última sentencia no es un Return explícito, envolvemos la expresión implícita final
            if !matches!(ir_body.last(), Some(IrStmt::Return(_))) {
                let trailing = match ir_body.last() {
                    Some(IrStmt::Expr(_)) => match ir_body.pop() {
                        Some(IrStmt::Expr(e)) => Some(e),
                        _ => None,
                    },
                    _ => None,
                };
                ir_body.extend(Self::wrap_return_with_ensures(trailing, &ensures_exprs, &f.name));
            }
        }

        for contract in &f.contracts {
            if let ContractClause::Requires(expr) = contract {
                let cond = self.lower_expr(expr);
                ir_body.insert(0, IrStmt::Assert {
                    condition: cond,
                    message: format!("Precondición 'requires' fallida al invocar '{}'", f.name),
                });
            }
        }

        IrFunction {
            name: f.name.clone(),
            params,
            return_type: IrType::Unit,
            is_task,
            body: ir_body,
        }
    }

    fn wrap_return_with_ensures(
        ret_expr: Option<IrExpr>,
        ensures_exprs: &[IrExpr],
        fn_name: &str,
    ) -> Vec<IrStmt> {
        let mut out = Vec::new();
        out.push(IrStmt::Let {
            name: "result".into(),
            value: ret_expr.unwrap_or(IrExpr::Literal(Literal::Int(0))),
        });

        for cond in ensures_exprs {
            out.push(IrStmt::Assert {
                condition: cond.clone(),
                message: format!("Postcondición 'ensures' fallida al salir de '{}'", fn_name),
            });
        }

        out.push(IrStmt::Return(Some(IrExpr::Var("result".into()))));
        out
    }

    fn inject_ensures_block(
        stmts: Vec<IrStmt>,
        ensures_exprs: &[IrExpr],
        fn_name: &str,
    ) -> Vec<IrStmt> {
        let mut out = Vec::new();
        for stmt in stmts {
            match stmt {
                IrStmt::Return(opt_e) => {
                    let rewritten = opt_e.map(|e| Self::inject_ensures_expr(e, ensures_exprs, fn_name));
                    out.extend(Self::wrap_return_with_ensures(rewritten, ensures_exprs, fn_name));
                }
                IrStmt::While { condition, body } => {
                    out.push(IrStmt::While {
                        condition: Self::inject_ensures_expr(condition, ensures_exprs, fn_name),
                        body: Self::inject_ensures_block(body, ensures_exprs, fn_name),
                    });
                }
                IrStmt::Sync(inner) => {
                    out.push(IrStmt::Sync(Self::inject_ensures_block(inner, ensures_exprs, fn_name)));
                }
                IrStmt::Let { name, value } => {
                    out.push(IrStmt::Let {
                        name,
                        value: Self::inject_ensures_expr(value, ensures_exprs, fn_name),
                    });
                }
                IrStmt::Assign { target, value } => {
                    out.push(IrStmt::Assign {
                        target,
                        value: Self::inject_ensures_expr(value, ensures_exprs, fn_name),
                    });
                }
                IrStmt::ListPush { target, value } => {
                    out.push(IrStmt::ListPush {
                        target,
                        value: Self::inject_ensures_expr(value, ensures_exprs, fn_name),
                    });
                }
                IrStmt::Expr(e) => {
                    out.push(IrStmt::Expr(Self::inject_ensures_expr(e, ensures_exprs, fn_name)));
                }
                IrStmt::Spawn(e) => {
                    out.push(IrStmt::Spawn(Self::inject_ensures_expr(e, ensures_exprs, fn_name)));
                }
                IrStmt::Assert { condition, message } => {
                    out.push(IrStmt::Assert {
                        condition: Self::inject_ensures_expr(condition, ensures_exprs, fn_name),
                        message,
                    });
                }
                other => out.push(other),
            }
        }
        out
    }

    fn inject_ensures_expr(expr: IrExpr, ensures_exprs: &[IrExpr], fn_name: &str) -> IrExpr {
        match expr {
            IrExpr::If { condition, then_branch, else_branch } => IrExpr::If {
                condition: Box::new(Self::inject_ensures_expr(*condition, ensures_exprs, fn_name)),
                then_branch: Self::inject_ensures_block(then_branch, ensures_exprs, fn_name),
                else_branch: else_branch.map(|b| Self::inject_ensures_block(b, ensures_exprs, fn_name)),
            },
            IrExpr::Block(stmts) => {
                IrExpr::Block(Self::inject_ensures_block(stmts, ensures_exprs, fn_name))
            }
            IrExpr::Match { target, arms } => IrExpr::Match {
                target: Box::new(Self::inject_ensures_expr(*target, ensures_exprs, fn_name)),
                arms: arms
                    .into_iter()
                    .map(|arm| IrMatchArm {
                        pattern: arm.pattern,
                        body: Self::inject_ensures_block(arm.body, ensures_exprs, fn_name),
                    })
                    .collect(),
            },
            IrExpr::ListLiteral(elems) => IrExpr::ListLiteral(
                elems
                    .into_iter()
                    .map(|e| Self::inject_ensures_expr(e, ensures_exprs, fn_name))
                    .collect(),
            ),
            IrExpr::Index { base, index } => IrExpr::Index {
                base: Box::new(Self::inject_ensures_expr(*base, ensures_exprs, fn_name)),
                index: Box::new(Self::inject_ensures_expr(*index, ensures_exprs, fn_name)),
            },
            IrExpr::EnumInit { enum_name, variant, args } => IrExpr::EnumInit {
                enum_name,
                variant,
                args: args
                    .into_iter()
                    .map(|a| Self::inject_ensures_expr(a, ensures_exprs, fn_name))
                    .collect(),
            },
            IrExpr::Binary { op, left, right } => IrExpr::Binary {
                op,
                left: Box::new(Self::inject_ensures_expr(*left, ensures_exprs, fn_name)),
                right: Box::new(Self::inject_ensures_expr(*right, ensures_exprs, fn_name)),
            },
            IrExpr::Unary { op, operand } => IrExpr::Unary {
                op,
                operand: Box::new(Self::inject_ensures_expr(*operand, ensures_exprs, fn_name)),
            },
            IrExpr::Call { callee, args } => IrExpr::Call {
                callee: Box::new(Self::inject_ensures_expr(*callee, ensures_exprs, fn_name)),
                args: args.into_iter().map(|a| Self::inject_ensures_expr(a, ensures_exprs, fn_name)).collect(),
            },
            IrExpr::FieldAccess { base, field } => IrExpr::FieldAccess {
                base: Box::new(Self::inject_ensures_expr(*base, ensures_exprs, fn_name)),
                field,
            },
            IrExpr::StructInit { name, fields } => IrExpr::StructInit {
                name,
                fields: fields
                    .into_iter()
                    .map(|(k, v)| (k, Self::inject_ensures_expr(v, ensures_exprs, fn_name)))
                    .collect(),
            },
            other => other,
        }
    }

    fn lower_task(&mut self, t: &TaskDecl) -> IrFunction {
        let params = t.params.iter().map(|p| IrParam {
            name: p.name.clone(),
            ty: IrType::Named("Unknown".into()),
            qualifier: p.qualifier.clone(),
        }).collect();

        IrFunction {
            name: t.name.clone(),
            params,
            return_type: IrType::Unit,
            is_task: true,
            body: self.lower_block(&t.body),
        }
    }

    fn lower_type_decl(&mut self, t: &TypeDecl) -> IrTypeDef {
        IrTypeDef {
            name: t.name.clone(),
            base_type: IrType::Named("Unknown".into()),
            refinement: t.refinement.as_ref().map(|r| self.lower_expr(r)),
        }
    }

    fn lower_block(&mut self, block: &Block) -> Vec<IrStmt> {
        block.statements.iter().map(|s| self.lower_statement(&s.node)).collect()
    }

    fn lower_statement(&mut self, stmt: &Statement) -> IrStmt {
        match stmt {
            Statement::Let { name, value, .. } => IrStmt::Let {
                name: name.clone(),
                value: self.lower_expr(value),
            },
            Statement::Assignment { target, value } => IrStmt::Assign {
                target: target.clone(),
                value: self.lower_expr(value),
            },
            Statement::While { condition, body } => IrStmt::While {
                condition: self.lower_expr(condition),
                body: self.lower_block(body),
            },
            Statement::Break => IrStmt::Break,
            Statement::Continue => IrStmt::Continue,
            Statement::Expr(Expr::Call { callee, args }) => {
                if let Expr::FieldAccess { base, field } = &**callee {
                    if field == "push" && args.len() == 1 {
                        if let Expr::Variable(target) = &**base {
                            return IrStmt::ListPush {
                                target: target.clone(),
                                value: self.lower_expr(&args[0]),
                            };
                        }
                    }
                }
                IrStmt::Expr(self.lower_expr(&Expr::Call {
                    callee: callee.clone(),
                    args: args.clone(),
                }))
            }
            Statement::Expr(e) => IrStmt::Expr(self.lower_expr(e)),
            Statement::Sync(b) => IrStmt::Sync(self.lower_block(b)),
            Statement::Return(opt_e) => IrStmt::Return(opt_e.as_ref().map(|e| self.lower_expr(e))),
            Statement::Spawn(e) => IrStmt::Spawn(self.lower_expr(e)),
        }
    }

    fn lower_pattern(&self, pattern: &Pattern) -> IrPattern {
        match pattern {
            Pattern::Wildcard => IrPattern::Wildcard,
            Pattern::Literal(lit) => IrPattern::Literal(lit.clone()),
            Pattern::Variable(name) => {
                if self.unit_variants.contains(name) {
                    IrPattern::Variant {
                        variant: name.clone(),
                        subpatterns: vec![],
                    }
                } else {
                    IrPattern::Variable(name.clone())
                }
            }
            Pattern::Variant { name, subpatterns, .. } => IrPattern::Variant {
                variant: name.clone(),
                subpatterns: subpatterns.iter().map(|p| self.lower_pattern(p)).collect(),
            },
        }
    }

    pub fn lower_expr(&mut self, expr: &Expr) -> IrExpr {
        match expr {
            Expr::Literal(lit) => IrExpr::Literal(lit.clone()),
            Expr::Variable(var) => IrExpr::Var(var.clone()),
            Expr::FieldAccess { base, field } => IrExpr::FieldAccess {
                base: Box::new(self.lower_expr(base)),
                field: field.clone(),
            },
            Expr::Call { callee, args } => IrExpr::Call {
                callee: Box::new(self.lower_expr(callee)),
                args: args.iter().map(|a| self.lower_expr(a)).collect(),
            },
            Expr::Pipeline { left, right } => {
                let lower_left = self.lower_expr(left);
                match self.lower_expr(right) {
                    IrExpr::Call { callee, mut args } => {
                        args.insert(0, lower_left);
                        IrExpr::Call { callee, args }
                    }
                    other => IrExpr::Call {
                        callee: Box::new(other),
                        args: vec![lower_left],
                    },
                }
            }
            Expr::Binary { op, left, right } => IrExpr::Binary {
                op: op.clone(),
                left: Box::new(self.lower_expr(left)),
                right: Box::new(self.lower_expr(right)),
            },
            Expr::Unary { op, operand } => IrExpr::Unary {
                op: op.clone(),
                operand: Box::new(self.lower_expr(operand)),
            },
            Expr::If {
                condition,
                then_branch,
                else_branch,
            } => IrExpr::If {
                condition: Box::new(self.lower_expr(condition)),
                then_branch: self.lower_block(then_branch),
                else_branch: else_branch.as_ref().map(|b| self.lower_block(b)),
            },
            Expr::StructInit { name, fields } => IrExpr::StructInit {
                name: name.clone(),
                fields: fields
                    .iter()
                    .map(|(k, v)| (k.clone(), self.lower_expr(v)))
                    .collect(),
            },
            Expr::ListLiteral(elements) => {
                IrExpr::ListLiteral(elements.iter().map(|e| self.lower_expr(e)).collect())
            }
            Expr::Index { base, index } => IrExpr::Index {
                base: Box::new(self.lower_expr(base)),
                index: Box::new(self.lower_expr(index)),
            },
            Expr::Path { type_name, member, args } => IrExpr::EnumInit {
                enum_name: type_name.clone(),
                variant: member.clone(),
                args: args
                    .as_ref()
                    .map(|a| a.iter().map(|e| self.lower_expr(e)).collect())
                    .unwrap_or_default(),
            },
            Expr::Block(b) => IrExpr::Block(self.lower_block(b)),
            Expr::Match { target, arms } => IrExpr::Match {
                target: Box::new(self.lower_expr(target)),
                arms: arms
                    .iter()
                    .map(|arm| {
                        let body = match &arm.body {
                            Expr::Block(b) => self.lower_block(b),
                            other => vec![IrStmt::Expr(self.lower_expr(other))],
                        };
                        IrMatchArm {
                            pattern: self.lower_pattern(&arm.pattern),
                            body,
                        }
                    })
                    .collect(),
            },
        }
    }
}