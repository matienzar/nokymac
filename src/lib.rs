pub mod frontend {
    pub mod ast;
    pub mod lexer;
    pub mod parser;
}

pub mod semantic {
    pub mod typecheck;
}

pub mod ir;

pub mod runtime {
    pub mod vm;
}