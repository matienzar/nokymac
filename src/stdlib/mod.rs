pub mod caps;
pub mod core;
pub mod crypto;
pub mod security;
pub mod tensor;

use crate::frontend::ast::{LinearQualifier, TypeExpr, Variant};
use crate::runtime::vm::{MemoryStats, Value, VmLimits};

/// Firma estática para funciones nativas de tipos fijos en `src/stdlib/`.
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

/// Tipos nativos opacos (capacidades y recursos) reconocidos estáticamente por el compilador.
pub fn builtin_opaque_types() -> &'static [&'static str] {
    &["FsCap", "NetCap", "Matrix"]
}

/// Tipos suma (ADTs) predeclarados en la plataforma Nokyma para manejo seguro sin excepciones.
pub fn builtin_enums() -> Vec<(&'static str, Vec<Variant>)> {
    vec![(
        "EnvelopeResult",
        vec![
            Variant {
                name: "Verified".into(),
                parameters: vec![t_simple("String"), t_simple("Int"), t_simple("String")],
            },
            Variant {
                name: "Rejected".into(),
                parameters: vec![t_simple("String")],
            },
        ],
    )]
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

/// Firmas estáticas exactas de las primitivas de stdlib.
pub fn fixed_signatures() -> Vec<StdlibSignature> {
    vec![
        // Tensores legacy (v1.0)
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
        // Capacidades sin autoridad ambiental (Hito 2.2)
        StdlibSignature {
            name: "fs_sandbox",
            params: vec![t_simple("String")],
            return_type: t_simple("FsCap"),
        },
        StdlibSignature {
            name: "fs_narrow",
            params: vec![t_borrow("FsCap"), t_simple("String")],
            return_type: t_simple("FsCap"),
        },
        StdlibSignature {
            name: "fs_readonly",
            params: vec![t_borrow("FsCap")],
            return_type: t_simple("FsCap"),
        },
        StdlibSignature {
            name: "fs_is_readonly",
            params: vec![t_borrow("FsCap")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "net_sandbox",
            params: vec![t_list(t_simple("String"))],
            return_type: t_simple("NetCap"),
        },
        StdlibSignature {
            name: "net_narrow",
            params: vec![t_borrow("NetCap"), t_list(t_simple("String"))],
            return_type: t_simple("NetCap"),
        },
        StdlibSignature {
            name: "net_allows",
            params: vec![t_borrow("NetCap"), t_simple("String")],
            return_type: t_simple("Bool"),
        },
        // Criptografía e integridad entre agentes (Hito 2.2)
        StdlibSignature {
            name: "sha256",
            params: vec![t_simple("String")],
            return_type: t_simple("String"),
        },
        StdlibSignature {
            name: "hmac_sha256",
            params: vec![t_simple("String"), t_simple("String")],
            return_type: t_simple("String"),
        },
        StdlibSignature {
            name: "constant_time_eq",
            params: vec![t_simple("String"), t_simple("String")],
            return_type: t_simple("Bool"),
        },
        StdlibSignature {
            name: "seal_envelope",
            params: vec![
                t_simple("String"),
                t_simple("String"),
                t_simple("Int"),
                t_simple("String"),
            ],
            return_type: t_simple("String"),
        },
        StdlibSignature {
            name: "verify_envelope",
            params: vec![t_simple("String"), t_simple("String"), t_simple("Int")],
            return_type: t_simple("EnvelopeResult"),
        },
        // Motor Matricial 2D Contiguo + Perceus In-Place (Hito 2.3)
        StdlibSignature {
            name: "matrix_zeros",
            params: vec![t_simple("Int"), t_simple("Int")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_fill",
            params: vec![t_simple("Int"), t_simple("Int"), t_simple("Float")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_identity",
            params: vec![t_simple("Int")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_from_list",
            params: vec![t_simple("Int"), t_simple("Int"), t_list(t_simple("Float"))],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_to_list",
            params: vec![t_borrow("Matrix")],
            return_type: t_list(t_simple("Float")),
        },
        StdlibSignature {
            name: "matrix_rows",
            params: vec![t_borrow("Matrix")],
            return_type: t_simple("Int"),
        },
        StdlibSignature {
            name: "matrix_cols",
            params: vec![t_borrow("Matrix")],
            return_type: t_simple("Int"),
        },
        StdlibSignature {
            name: "matrix_get",
            params: vec![t_borrow("Matrix"), t_simple("Int"), t_simple("Int")],
            return_type: t_simple("Float"),
        },
        StdlibSignature {
            name: "matrix_set",
            params: vec![
                t_unique("Matrix"),
                t_simple("Int"),
                t_simple("Int"),
                t_simple("Float"),
            ],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_scale",
            params: vec![t_unique("Matrix"), t_simple("Float")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_relu",
            params: vec![t_unique("Matrix")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_add",
            params: vec![t_unique("Matrix"), t_borrow("Matrix")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_sub",
            params: vec![t_unique("Matrix"), t_borrow("Matrix")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_hadamard",
            params: vec![t_unique("Matrix"), t_borrow("Matrix")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_matmul",
            params: vec![t_borrow("Matrix"), t_borrow("Matrix")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_transpose",
            params: vec![t_borrow("Matrix")],
            return_type: t_unique("Matrix"),
        },
        StdlibSignature {
            name: "matrix_sum",
            params: vec![t_borrow("Matrix")],
            return_type: t_simple("Float"),
        },
        StdlibSignature {
            name: "matrix_dot",
            params: vec![t_borrow("Matrix"), t_borrow("Matrix")],
            return_type: t_simple("Float"),
        },
    ]
}

/// Despachador central de llamadas nativas compartido por `BytecodeVm` y `VirtualMachine` (IR).
/// Recibe `eval_args` por valor para preservar `Arc::strong_count == 1` en movimientos Perceus.
pub fn call_stdlib(
    func_name: &str,
    eval_args: Vec<Value>,
    stats: &mut MemoryStats,
    limits: &VmLimits,
) -> Result<Value, String> {
    if let Some(res) = core::try_call(func_name, &eval_args) {
        return res;
    }
    if let Some(res) = caps::try_call_caps(func_name, &eval_args) {
        return res;
    }
    if let Some(res) = security::try_call_security(func_name, &eval_args) {
        return res;
    }
    if let Some(res) = tensor::try_call_tensor(func_name, eval_args, stats, limits) {
        return res;
    }

    Err(format!(
        "Función no encontrada (ni usuario ni stdlib): {}",
        func_name
    ))
}
