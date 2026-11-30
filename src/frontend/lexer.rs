use logos::{Logos, Span};

#[derive(Logos, Debug, PartialEq, Clone)]
#[logos(skip r"[ \t\n\f]+")]
#[logos(skip r"//[^\n]*")]
#[logos(skip r"/\*([^*]|\*[^/])*\*/")]

pub enum Token {
    // Palabras clave
    #[token("import")] KwImport,
    #[token("interface")] KwInterface,
    #[token("impl")] KwImpl,
    #[token("for")] KwFor,
    #[token("type")] KwType,
    #[token("where")] KwWhere,
    #[token("struct")] KwStruct,
    #[token("Channel")] KwChannel,
    #[token("fn")] KwFn,
    #[token("task")] KwTask,
    #[token("let")] KwLet,
    #[token("mut")] KwMut,
    #[token("if")] KwIf,
    #[token("else")] KwElse,
    #[token("while")] KwWhile,
    #[token("break")] KwBreak,
    #[token("continue")] KwContinue,
    #[token("sync")] KwSync,
    #[token("spawn")] KwSpawn,
    #[token("return")] KwReturn,
    #[token("match")] KwMatch,
    #[token("arena")] KwArena,
    #[token("requires")] KwRequires,
    #[token("ensures")] KwEnsures,
    #[token("unique")] KwUnique,
    #[token("borrow")] KwBorrow,

    // Operadores
    #[token("|>")] Pipe,
    #[token("|")] Bar,
    #[token("->")] Arrow,
    #[token("=>")] FatArrow,
    #[token("::")] DoubleColon,
    #[token("=")] Assign,
    #[token(":")] Colon,
    #[token(",")] Comma,
    #[token(".")] Dot,
    #[token("_", priority = 10)] Underscore,

    // Agrupación
    #[token("(")] LParen,
    #[token(")")] RParen,
    #[token("{")] LBrace,
    #[token("}")] RBrace,
    #[token("[")] LBracket,
    #[token("]")] RBracket,

    // Matemáticas y Lógica
    #[token("+")] Plus,
    #[token("-")] Minus,
    #[token("*")] Star,
    #[token("/")] Slash,
    #[token("%")] Percent,
    #[token("==")] Eq,
    #[token("!=")] Neq,
    #[token("<=")] Lte,
    #[token(">=")] Gte,
    #[token("<")] Lt,
    #[token(">")] Gt,
    #[token("and")] KwAnd,
    #[token("or")] KwOr,
    #[token("not")] KwNot,

    // Identificadores y Literales
    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().to_string())]
    Ident(String),
    #[regex(r"[0-9]+\.[0-9]+", |lex| lex.slice().parse::<f64>().ok())]
    FloatLit(f64),
    #[regex(r"[0-9]+", |lex| lex.slice().parse::<i64>().ok())]
    IntLit(i64),
    #[regex(r#""([^"\\]|\\.)*""#, |lex| {
        let s = lex.slice();
        s[1..s.len() - 1].to_string()
    })]
    StringLit(String),
    #[token("true")] BoolTrue,
    #[token("false")] BoolFalse,
}

pub struct SpannedToken {
    pub token: Token,
    pub span: Span,
}

pub fn tokenize(source: &str) -> Result<Vec<SpannedToken>, (String, Span)> {
    let mut lexer = Token::lexer(source);
    let mut tokens = Vec::new();

    while let Some(res) = lexer.next() {
        match res {
            Ok(token) => tokens.push(SpannedToken {
                token,
                span: lexer.span(),
            }),
            Err(_) => {
                return Err((
                    format!("Token no reconocido: '{}'", lexer.slice()),
                    lexer.span(),
                ));
            }
        }
    }
    Ok(tokens)
}
