pub mod diagnostics;
pub mod docgen;
pub mod mcp;
pub mod stdlib;

pub mod frontend {
    pub mod ast;
    pub mod lexer;
    pub mod loader;
    pub mod parser;
}

pub mod semantic {
    pub mod typecheck;
}

pub mod ir;

pub mod runtime {
    pub mod bytecode;
    pub mod vm;
}