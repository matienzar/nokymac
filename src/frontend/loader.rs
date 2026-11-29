use crate::frontend::ast::{Program, Span, Spanned, TopLevelDecl};
use crate::frontend::{lexer, parser};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct LoadError {
    pub file: PathBuf,
    pub phase: &'static str,
    pub message: String,
    pub source: Option<String>,
    pub span: Option<Span>,
}

/// Carga un archivo `.nk` resolviendo de forma determinista todos los `import "ruta.nk"`
/// relativos al archivo que los declara, evitando duplicados y detectando ciclos.
pub fn load_program_from_file(entry_path: &Path) -> Result<(Program, String), LoadError> {
    let mut loaded = HashSet::new();
    let mut in_progress = HashSet::new();
    let mut merged_decls: Vec<Spanned<TopLevelDecl>> = Vec::new();

    let entry_source = load_recursive(
        entry_path,
        &mut loaded,
        &mut in_progress,
        &mut merged_decls,
    )?;

    Ok((
        Program {
            declarations: merged_decls,
        },
        entry_source,
    ))
}

fn load_recursive(
    path: &Path,
    loaded: &mut HashSet<PathBuf>,
    in_progress: &mut HashSet<PathBuf>,
    merged_decls: &mut Vec<Spanned<TopLevelDecl>>,
) -> Result<String, LoadError> {
    let canonical = fs::canonicalize(path).map_err(|err| LoadError {
        file: path.to_path_buf(),
        phase: "io",
        message: format!("No se pudo abrir '{}': {}", path.display(), err),
        source: None,
        span: None,
    })?;

    if in_progress.contains(&canonical) {
        return Err(LoadError {
            file: path.to_path_buf(),
            phase: "module",
            message: format!(
                "Ciclo de importación detectado al incluir '{}'",
                path.display()
            ),
            source: None,
            span: None,
        });
    }

    if loaded.contains(&canonical) {
        return fs::read_to_string(&canonical).map_err(|err| LoadError {
            file: path.to_path_buf(),
            phase: "io",
            message: format!("Error leyendo '{}': {}", path.display(), err),
            source: None,
            span: None,
        });
    }

    in_progress.insert(canonical.clone());

    let source = fs::read_to_string(&canonical).map_err(|err| LoadError {
        file: path.to_path_buf(),
        phase: "io",
        message: format!("Error leyendo '{}': {}", path.display(), err),
        source: None,
        span: None,
    })?;

    let tokens = lexer::tokenize(&source).map_err(|(msg, span)| LoadError {
        file: path.to_path_buf(),
        phase: "lex",
        message: msg,
        source: Some(source.clone()),
        span: Some(span),
    })?;

    let ast = parser::Parser::new(tokens)
        .parse_program()
        .map_err(|err| LoadError {
            file: path.to_path_buf(),
            phase: "parse",
            message: err.message,
            source: Some(source.clone()),
            span: Some(err.span),
        })?;

    let base_dir = canonical.parent().unwrap_or_else(|| Path::new("."));

    for decl in ast.declarations {
        match decl.node {
            TopLevelDecl::Import(rel_path) => {
                let target = base_dir.join(&rel_path);
                let _ = load_recursive(&target, loaded, in_progress, merged_decls)?;
            }
            other => {
                merged_decls.push(Spanned {
                    node: other,
                    span: decl.span,
                });
            }
        }
    }

    in_progress.remove(&canonical);
    loaded.insert(canonical);
    Ok(source)
}
