pub mod core;

use crate::frontend::ast::{LinearQualifier, TypeExpr};
use crate::runtime::vm::Value;

/// Firma estática para funciones nativas de tipos fijos en `src/stdlib/`.
/// Las funciones polimórficas (`print`, `to_string`, `channel`, etc.) se validan en `builtins_check.rs`.
#[derive(Debug, Clone)]
pub struct StdlibSignature {
    pub name: &'static str,
    pub params: Vec<TypeExpr>,
    pub return_type: TypeExpr,
}

pub fn t_simple(name: &str) -> TypeExpr {
    TypeExpr::Simple {
        qualifier: None,
        name: name.into(),
        generics: vec![],
    }
}

pub fn t_unique(name: &str) -> TypeExpr {
    TypeExpr::Simple {
        qualifier: Some(LinearQualifier::Unique),
        name: name.into(),
        generics: vec![],
    }
}

pub fn t_borrow(name: &str) -> TypeExpr {
    TypeExpr::Simple {
        qualifier: Some(LinearQualifier::Borrow),
        name: name.into(),
        generics: vec![],
    }
}

pub fn t_list(inner: TypeExpr) -> TypeExpr {
    TypeExpr::Simple {
        qualifier: None,
        name: "List".into(),
        generics: vec![inner],
    }
}

/// Lista de identificadores reservados en el entorno base para funciones stdlib polimórficas y fijas.
pub fn all_builtin_names() -> Vec<&'static str> {
    let mut names = vec![
        "print",
        "to_string",
        "to_int",
        "to_float",
        "channel",
        "send",
        "recv",
    ];
    for sig in fixed_signatures() {
        names.push(sig.name);
    }
    names
}

/// Firmas estáticas exactas de las primitivas de stdlib (crecerá modularmente en Hitos 2.2 - 2.5).
pub fn fixed_signatures() -> Vec<StdlibSignature> {
    vec![
        StdlibSignature {
            name: "normalize",
            params: vec![t_unique("Tensor")],
            return_type: t_unique("Tensor"),
        },
        StdlibSignature {
            name: "compute",
            params: vec![t_unique("Tensor"), t_simple("Int")],
            return_type: t_unique("Tensor"),
        },
        StdlibSignature {
            name: "calculate_metrics",
            params: vec![t_borrow("Tensor")],
            return_type: t_simple("Unit"),
        },
    ]
}

/// Despachador central de llamadas nativas compartido por `BytecodeVm` y `VirtualMachine` (IR).
pub fn call_stdlib(func_name: &str, eval_args: &[Value]) -> Result<Value, String> {
    if let Some(res) = core::try_call(func_name, eval_args) {
        return res;
    }

    Err(format!(
        "Función no encontrada (ni usuario ni stdlib): {}",
        func_name
    ))
}
