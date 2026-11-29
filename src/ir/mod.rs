use crate::frontend::ast::{BinaryOp, LinearQualifier, Literal, UnaryOp};
use serde::{Deserialize, Serialize};

pub mod lower;
pub mod perceus;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IrModule {
    pub functions: Vec<IrFunction>,
    pub types: Vec<IrTypeDef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IrTypeDef {
    pub name: String,
    // Por ahora simplificamos la definición a un alias de tipo IR
    pub base_type: IrType, 
    pub refinement: Option<IrExpr>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum IrType {
    Named(String),
    Unique(Box<IrType>),
    Borrow(Box<IrType>),
    Unit,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IrParam {
    pub name: String,
    pub ty: IrType,
    pub qualifier: Option<LinearQualifier>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IrFunction {
    pub name: String,
    pub params: Vec<IrParam>,
    pub return_type: IrType,
    pub is_task: bool,
    pub body: Vec<IrStmt>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum IrStmt {
    Let {
        name: String,
        value: IrExpr,
    },
    Assert {
        condition: IrExpr,
        message: String,
    },
    Assign {
        target: String,
        value: IrExpr,
    },
    ListPush {
        target: String,
        value: IrExpr,
    },
    While {
        condition: IrExpr,
        body: Vec<IrStmt>,
    },
    Break,
    Continue,
    Expr(IrExpr),
    Return(Option<IrExpr>),
    Sync(Vec<IrStmt>),
    Spawn(IrExpr),
    
    // Primitivas de Perceus (se inyectarán en la siguiente pasada)
    Dup(String),
    Drop(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IrMatchArm {
    pub pattern: IrPattern,
    pub body: Vec<IrStmt>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum IrPattern {
    Wildcard,
    Literal(Literal),
    Variable(String),
    Variant {
        variant: String,
        subpatterns: Vec<IrPattern>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum IrExpr {
    Literal(Literal),
    Var(String),
    Move(String), // Consumo destructivo de una variable
    FieldAccess {
        base: Box<IrExpr>,
        field: String,
    },
    Call {
        callee: Box<IrExpr>,
        args: Vec<IrExpr>,
    },
    Binary {
        op: BinaryOp,
        left: Box<IrExpr>,
        right: Box<IrExpr>,
    },
    Unary {
        op: UnaryOp,
        operand: Box<IrExpr>,
    },
    If {
        condition: Box<IrExpr>,
        then_branch: Vec<IrStmt>,
        else_branch: Option<Vec<IrStmt>>,
    },
    StructInit {
        name: String,
        fields: Vec<(String, IrExpr)>,
    },
    ListLiteral(Vec<IrExpr>),
    Index {
        base: Box<IrExpr>,
        index: Box<IrExpr>,
    },
    EnumInit {
        enum_name: String,
        variant: String,
        args: Vec<IrExpr>,
    },
    Block(Vec<IrStmt>),
    Match {
        target: Box<IrExpr>,
        arms: Vec<IrMatchArm>,
    },
}
