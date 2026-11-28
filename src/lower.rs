use crate::ast::*;
use crate::ir::*;

pub struct LoweringContext;

impl LoweringContext {
    pub fn new() -> Self {
        Self
    }

    pub fn lower_program(&mut self, prog: &Program) -> IrModule {
        let mut functions = Vec::new();
        let mut types = Vec::new();

        for decl in &prog.declarations {
            match &decl.node {
                TopLevelDecl::Fn(f) => functions.push(self.lower_fn(f, false)),
                TopLevelDecl::Task(t) => functions.push(self.lower_task(t)),
                TopLevelDecl::Type(t) => types.push(self.lower_type_decl(t)),
                // NUEVO: Por ahora, el lowering ignora la declaración del struct 
                // (ya que no genera código ejecutable per se, solo metadatos de tipos)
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

        // INYECCIÓN DE CONTRATOS EN EL IR
        for contract in &f.contracts {
            match contract {
                ContractClause::Requires(expr) => {
                    let cond = self.lower_expr(expr);
                    // Las precondiciones se inyectan al inicio de la función
                    ir_body.insert(0, IrStmt::Assert {
                        condition: cond,
                        message: format!("Precondición 'requires' fallida al invocar '{}'", f.name)
                    });
                }
                ContractClause::Ensures(_expr) => {
                    // Nota: para implementar 'ensures' completo hay que mapear la variable 'result' al valor de retorno.
                    // Lo dejamos preparado en la estructura para la siguiente iteración.
                }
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
            Statement::Expr(e) => IrStmt::Expr(self.lower_expr(e)),
            Statement::Sync(b) => IrStmt::Sync(self.lower_block(b)),
            Statement::Return(opt_e) => IrStmt::Return(opt_e.as_ref().map(|e| self.lower_expr(e))),
            Statement::Spawn(e) => IrStmt::Spawn(self.lower_expr(e)),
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
            // LA MAGIA: Desugaring de Pipeline a llamadas anidadas
            // a |> f(b)  =>  f(a, b)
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
            _ => IrExpr::Literal(Literal::Bool(false)), // Fallback temporal para match/block
            
        }
    }
}
