use crate::frontend::ast::*;
use crate::frontend::lexer::{SpannedToken, Token};

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}

pub struct Parser {
    tokens: Vec<SpannedToken>,
    cursor: usize,
}

impl Parser {
    pub fn new(tokens: Vec<SpannedToken>) -> Self {
        Self { tokens, cursor: 0 }
    }

    pub fn parse_program(&mut self) -> Result<Program, ParseError> {
        let mut declarations = Vec::new();
        while !self.is_at_end() {
            declarations.push(self.parse_top_level_decl()?);
        }
        Ok(Program { declarations })
    }

    fn parse_top_level_decl(&mut self) -> Result<Spanned<TopLevelDecl>, ParseError> {
        let start = self.current_span().start;
        match self.peek_token() {
            Some(Token::KwType) => Ok(Spanned {
                node: TopLevelDecl::Type(self.parse_type_decl()?),
                span: start..self.previous_span().end,
            }),
            Some(Token::KwFn) => Ok(Spanned {
                node: TopLevelDecl::Fn(self.parse_fn_decl()?),
                span: start..self.previous_span().end,
            }),
            Some(Token::KwTask) => Ok(Spanned {
                node: TopLevelDecl::Task(self.parse_task_decl()?),
                span: start..self.previous_span().end,
            }),
            Some(Token::KwStruct) => Ok(Spanned {
                node: TopLevelDecl::Struct(self.parse_struct_decl()?),
                span: start..self.previous_span().end,
            }),
            _ => Err(ParseError {
                message: "Se esperaba 'type', 'fn', 'task' o 'struct'".into(),
                span: self.current_span(),
            }),
        }
    }

    fn parse_struct_decl(&mut self) -> Result<StructDecl, ParseError> {
        self.expect(Token::KwStruct)?;
        let name = self.expect_identifier()?;
        self.expect(Token::LBrace)?;

        let mut fields = Vec::new();
        while !self.check(Token::RBrace) && !self.is_at_end() {
            let field_name = self.expect_identifier()?;
            self.expect(Token::Colon)?;
            let type_expr = self.parse_type_expr()?;
            fields.push(FieldDecl {
                name: field_name,
                type_expr,
            });
            if !self.match_token(Token::Comma) {
                break;
            }
        }

        self.expect(Token::RBrace)?;
        Ok(StructDecl { name, fields })
    }

    fn parse_type_decl(&mut self) -> Result<TypeDecl, ParseError> {
        self.expect(Token::KwType)?;
        let name = self.expect_identifier()?;
        self.expect(Token::Assign)?;
        let type_expr = self.parse_type_expr()?;
        let refinement = if self.match_token(Token::KwWhere) {
            Some(self.parse_expr()?)
        } else {
            None
        };
        Ok(TypeDecl { name, type_expr, refinement })
    }

    fn parse_type_expr(&mut self) -> Result<TypeExpr, ParseError> {
        if self.match_token(Token::KwStruct) {
            self.expect(Token::LBrace)?;
            let mut fields = Vec::new();
            while !self.check(Token::RBrace) && !self.is_at_end() {
                let name = self.expect_identifier()?;
                self.expect(Token::Colon)?;
                let type_expr = self.parse_type_expr()?;
                fields.push(FieldDecl { name, type_expr });
                if !self.match_token(Token::Comma) { break; }
            }
            self.expect(Token::RBrace)?;
            return Ok(TypeExpr::Product(fields));
        }

        if self.match_token(Token::KwChannel) {
            self.expect(Token::LBracket)?;
            let inner = self.parse_type_expr()?;
            self.expect(Token::RBracket)?;
            return Ok(TypeExpr::Channel(Box::new(inner)));
        }

        let qualifier = if self.match_token(Token::KwUnique) { Some(LinearQualifier::Unique) }
        else if self.match_token(Token::KwBorrow) { Some(LinearQualifier::Borrow) }
        else { None };

        let name = self.expect_identifier()?;

        let mut generics = Vec::new();
        if self.match_token(Token::LBracket) {
            while !self.check(Token::RBracket) && !self.is_at_end() {
                generics.push(self.parse_type_expr()?);
                if !self.match_token(Token::Comma) { break; }
            }
            self.expect(Token::RBracket)?;
        }

        Ok(TypeExpr::Simple { qualifier, name, generics })
    }

    fn parse_fn_decl(&mut self) -> Result<FnDecl, ParseError> {
        self.expect(Token::KwFn)?;
        let name = self.expect_identifier()?;
        self.expect(Token::LParen)?;
        let mut params = Vec::new();
        while !self.check(Token::RParen) && !self.is_at_end() {
            params.push(self.parse_param()?);
            if !self.match_token(Token::Comma) { break; }
        }
        self.expect(Token::RParen)?;

        let return_type = if self.match_token(Token::Arrow) { Some(self.parse_type_expr()?) } else { None };

        let mut contracts = Vec::new();
        while self.check(Token::KwRequires) || self.check(Token::KwEnsures) {
            if self.match_token(Token::KwRequires) {
                contracts.push(ContractClause::Requires(self.parse_expr()?));
            } else if self.match_token(Token::KwEnsures) {
                contracts.push(ContractClause::Ensures(self.parse_expr()?));
            }
        }
        Ok(FnDecl { name, params, return_type, contracts, body: self.parse_block()? })
    }

    fn parse_task_decl(&mut self) -> Result<TaskDecl, ParseError> {
        self.expect(Token::KwTask)?;
        let name = self.expect_identifier()?;
        self.expect(Token::LParen)?;
        let mut params = Vec::new();
        while !self.check(Token::RParen) && !self.is_at_end() {
            params.push(self.parse_param()?);
            if !self.match_token(Token::Comma) { break; }
        }
        self.expect(Token::RParen)?;
        Ok(TaskDecl { name, params, body: self.parse_block()? })
    }

    fn parse_param(&mut self) -> Result<Param, ParseError> {
        let qualifier = if self.match_token(Token::KwUnique) { Some(LinearQualifier::Unique) }
        else if self.match_token(Token::KwBorrow) { Some(LinearQualifier::Borrow) }
        else { None };

        let name = self.expect_identifier()?;
        self.expect(Token::Colon)?;
        Ok(Param { qualifier, name, type_expr: self.parse_type_expr()? })
    }

    fn parse_block(&mut self) -> Result<Block, ParseError> {
        self.expect(Token::LBrace)?;
        let mut statements = Vec::new();
        while !self.check(Token::RBrace) && !self.is_at_end() {
            statements.push(self.parse_statement()?);
        }
        self.expect(Token::RBrace)?;
        Ok(Block { statements })
    }

    fn parse_statement(&mut self) -> Result<Spanned<Statement>, ParseError> {
        let start = self.current_span().start;

        if self.match_token(Token::KwLet) {
            let mutable = self.match_token(Token::KwMut);
            let name = self.expect_identifier()?;
            let type_expr = if self.match_token(Token::Colon) { Some(self.parse_type_expr()?) } else { None };
            self.expect(Token::Assign)?;
            let value = self.parse_expr()?;
            return Ok(Spanned { node: Statement::Let { name, mutable, type_expr, value }, span: start..self.previous_span().end });
        }

        if self.match_token(Token::KwWhile) {
            let condition = self.parse_expr()?;
            let body = self.parse_block()?;
            return Ok(Spanned { node: Statement::While { condition, body }, span: start..self.previous_span().end });
        }

        if self.match_token(Token::KwBreak) {
            return Ok(Spanned { node: Statement::Break, span: start..self.previous_span().end });
        }

        if self.match_token(Token::KwContinue) {
            return Ok(Spanned { node: Statement::Continue, span: start..self.previous_span().end });
        }

        if self.match_token(Token::KwSync) {
            return Ok(Spanned { node: Statement::Sync(self.parse_block()?), span: start..self.previous_span().end });
        }

        if self.match_token(Token::KwReturn) {
            let value = if !self.check(Token::RBrace) { Some(self.parse_expr()?) } else { None };
            return Ok(Spanned { node: Statement::Return(value), span: start..self.previous_span().end });
        }

        if self.match_token(Token::KwSpawn) {
            return Ok(Spanned { node: Statement::Spawn(self.parse_expr()?), span: start..self.previous_span().end });
        }

        let expr = self.parse_expr()?;
        if self.match_token(Token::Assign) {
            let value = self.parse_expr()?;
            let target = match expr {
                Expr::Variable(name) => name,
                Expr::FieldAccess { .. } => format!("{:?}", expr),
                _ => return Err(ParseError { message: "LValue inválido".into(), span: start..self.previous_span().end }),
            };
            return Ok(Spanned { node: Statement::Assignment { target, value }, span: start..self.previous_span().end });
        }

        Ok(Spanned { node: Statement::Expr(expr), span: start..self.previous_span().end })
    }

    pub fn parse_expr(&mut self) -> Result<Expr, ParseError> {
        self.parse_pipeline()
    }

    fn parse_pipeline(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.parse_or()?;
        while self.match_token(Token::Pipe) {
            let name = self.expect_identifier()?;
            let args = if self.match_token(Token::LParen) { self.parse_arg_list()? } else { Vec::new() };
            expr = Expr::Pipeline { left: Box::new(expr), right: Box::new(Expr::Call { callee: Box::new(Expr::Variable(name)), args }) };
        }
        Ok(expr)
    }

    fn parse_or(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_and()?;
        while self.match_token(Token::KwOr) {
            left = Expr::Binary { op: BinaryOp::Or, left: Box::new(left), right: Box::new(self.parse_and()?) };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_comparison()?;
        while self.match_token(Token::KwAnd) {
            left = Expr::Binary { op: BinaryOp::And, left: Box::new(left), right: Box::new(self.parse_comparison()?) };
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_term()?;
        while let Some(op) = self.match_comparison_op() {
            left = Expr::Binary { op, left: Box::new(left), right: Box::new(self.parse_term()?) };
        }
        Ok(left)
    }

    fn match_comparison_op(&mut self) -> Option<BinaryOp> {
        if self.match_token(Token::Eq) { Some(BinaryOp::Eq) }
        else if self.match_token(Token::Neq) { Some(BinaryOp::Neq) }
        else if self.match_token(Token::Lte) { Some(BinaryOp::Lte) }
        else if self.match_token(Token::Gte) { Some(BinaryOp::Gte) }
        else if self.match_token(Token::Lt) { Some(BinaryOp::Lt) }
        else if self.match_token(Token::Gt) { Some(BinaryOp::Gt) }
        else { None }
    }

    fn parse_term(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_factor()?;
        while let Some(op) = self.match_additive_op() {
            left = Expr::Binary { op, left: Box::new(left), right: Box::new(self.parse_factor()?) };
        }
        Ok(left)
    }

    fn match_additive_op(&mut self) -> Option<BinaryOp> {
        if self.match_token(Token::Plus) { Some(BinaryOp::Add) }
        else if self.match_token(Token::Minus) { Some(BinaryOp::Sub) }
        else { None }
    }

    fn parse_factor(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_unary()?;
        while let Some(op) = self.match_multiplicative_op() {
            left = Expr::Binary { op, left: Box::new(left), right: Box::new(self.parse_unary()?) };
        }
        Ok(left)
    }

    fn match_multiplicative_op(&mut self) -> Option<BinaryOp> {
        if self.match_token(Token::Star) { Some(BinaryOp::Mul) }
        else if self.match_token(Token::Slash) { Some(BinaryOp::Div) }
        else if self.match_token(Token::Percent) { Some(BinaryOp::Mod) }
        else { None }
    }

    fn parse_unary(&mut self) -> Result<Expr, ParseError> {
        if self.match_token(Token::KwNot) {
            return Ok(Expr::Unary { op: UnaryOp::Not, operand: Box::new(self.parse_unary()?) });
        }
        if self.match_token(Token::Minus) {
            return Ok(Expr::Unary { op: UnaryOp::Neg, operand: Box::new(self.parse_unary()?) });
        }
        self.parse_primary()
    }

    fn parse_if_expr(&mut self) -> Result<Expr, ParseError> {
        self.expect(Token::KwIf)?;
        let condition = Box::new(self.parse_expr()?);
        let then_branch = self.parse_block()?;
        let else_branch = if self.match_token(Token::KwElse) {
            if self.check(Token::KwIf) {
                let elif_start = self.current_span().start;
                let elif_expr = self.parse_if_expr()?;
                let elif_span = elif_start..self.previous_span().end;
                Some(Block {
                    statements: vec![Spanned {
                        node: Statement::Expr(elif_expr),
                        span: elif_span,
                    }],
                })
            } else {
                Some(self.parse_block()?)
            }
        } else {
            None
        };
        Ok(Expr::If {
            condition,
            then_branch,
            else_branch,
        })
    }

    fn parse_primary(&mut self) -> Result<Expr, ParseError> {
        if self.check(Token::KwIf) {
            return self.parse_if_expr();
        }

        if self.match_token(Token::KwMatch) {
            let target = Box::new(self.parse_expr()?);
            self.expect(Token::LBrace)?;
            let mut arms = Vec::new();
            while !self.check(Token::RBrace) && !self.is_at_end() {
                let pattern = self.parse_pattern()?;
                self.expect(Token::FatArrow)?;
                let body = if self.check(Token::LBrace) { Expr::Block(self.parse_block()?) } else { self.parse_expr()? };
                arms.push(MatchArm { pattern, body });
                if !self.match_token(Token::Comma) { break; }
            }
            self.expect(Token::RBrace)?;
            return Ok(Expr::Match { target, arms });
        }

        if let Some(Token::IntLit(val)) = self.peek_token() {
            self.advance();
            return Ok(Expr::Literal(Literal::Int(val)));
        }
        if let Some(Token::FloatLit(val)) = self.peek_token() {
            self.advance();
            return Ok(Expr::Literal(Literal::Float(val)));
        }
        if let Some(Token::StringLit(val)) = self.peek_token() {
            self.advance();
            return Ok(Expr::Literal(Literal::String(val)));
        }
        if self.match_token(Token::BoolTrue) { return Ok(Expr::Literal(Literal::Bool(true))); }
        if self.match_token(Token::BoolFalse) { return Ok(Expr::Literal(Literal::Bool(false))); }

        if self.match_token(Token::LParen) {
            let expr = self.parse_expr()?;
            self.expect(Token::RParen)?;
            return Ok(expr);
        }

        if let Some(Token::Ident(name)) = self.peek_token() {
            self.advance();

            let is_struct_init = self.check(Token::LBrace)
                && matches!(
                    (self.tokens.get(self.cursor + 1).map(|t| &t.token),
                     self.tokens.get(self.cursor + 2).map(|t| &t.token)),
                    (Some(Token::Ident(_)), Some(Token::Colon)) | (Some(Token::RBrace), _)
                );

            if is_struct_init {
                self.expect(Token::LBrace)?;
                let mut fields = Vec::new();
                while !self.check(Token::RBrace) && !self.is_at_end() {
                    let field_name = self.expect_identifier()?;
                    self.expect(Token::Colon)?;
                    let field_val = self.parse_expr()?;
                    fields.push((field_name, field_val));
                    if !self.match_token(Token::Comma) {
                        break;
                    }
                }
                self.expect(Token::RBrace)?;
                return Ok(Expr::StructInit { name, fields });
            }

            let mut expr = Expr::Variable(name);
            loop {
                if self.match_token(Token::LParen) {
                    expr = Expr::Call { callee: Box::new(expr), args: self.parse_arg_list()? };
                } else if self.match_token(Token::Dot) {
                    expr = Expr::FieldAccess { base: Box::new(expr), field: self.expect_identifier()? };
                } else {
                    break;
                }
            }
            return Ok(expr);
        }

        Err(ParseError { message: format!("Token inesperado: {:?}", self.peek_token()), span: self.current_span() })
    }

    fn parse_arg_list(&mut self) -> Result<Vec<Expr>, ParseError> {
        let mut args = Vec::new();
        while !self.check(Token::RParen) && !self.is_at_end() {
            args.push(self.parse_expr()?);
            if !self.match_token(Token::Comma) { break; }
        }
        self.expect(Token::RParen)?;
        Ok(args)
    }

    fn parse_pattern(&mut self) -> Result<Pattern, ParseError> {
        if self.match_token(Token::Underscore) { return Ok(Pattern::Wildcard); }
        let name = self.expect_identifier()?;
        if self.match_token(Token::LParen) {
            let mut subpatterns = Vec::new();
            while !self.check(Token::RParen) && !self.is_at_end() {
                subpatterns.push(self.parse_pattern()?);
                if !self.match_token(Token::Comma) { break; }
            }
            self.expect(Token::RParen)?;
            return Ok(Pattern::Variant { name, subpatterns });
        }
        Ok(Pattern::Variable(name))
    }

    fn peek_token(&self) -> Option<Token> { self.tokens.get(self.cursor).map(|t| t.token.clone()) }
    fn current_span(&self) -> Span { self.tokens.get(self.cursor).map(|t| t.span.clone()).unwrap_or_else(|| self.previous_span()) }
    fn previous_span(&self) -> Span { if self.cursor == 0 { 0..0 } else { self.tokens[self.cursor - 1].span.clone() } }
    fn is_at_end(&self) -> bool { self.cursor >= self.tokens.len() }
    fn advance(&mut self) { if !self.is_at_end() { self.cursor += 1; } }
    fn check(&self, token: Token) -> bool { self.peek_token() == Some(token) }
    fn match_token(&mut self, token: Token) -> bool { if self.check(token) { self.advance(); true } else { false } }

    fn expect(&mut self, token: Token) -> Result<(), ParseError> {
        if self.check(token.clone()) { self.advance(); Ok(()) }
        else { Err(ParseError { message: format!("Se esperaba {:?}", token), span: self.current_span() }) }
    }

    fn expect_identifier(&mut self) -> Result<String, ParseError> {
        if let Some(Token::Ident(id)) = self.peek_token() { self.advance(); Ok(id) }
        else { Err(ParseError { message: "Se esperaba un identificador".into(), span: self.current_span() }) }
    }
}