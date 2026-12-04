//! Diagnósticos deterministas legibles por humanos y por agentes IA (`--json`).
//!
//! Convierte desplazamientos de bytes (`Span`) a coordenadas exactas `(line, column)` base 1
//! y extrae el fragmento de código fuente afectado.
//!
//! ```rust
//! use nokymac::diagnostics::Diagnostic;
//!
//! let src = "fn main() -> Int {\n    let x: Int = \"texto\"\n    return x\n}";
//! let diag = Diagnostic::error("typecheck", "demo.nk", "Tipo incompatible".into(), Some(src), Some(&(23..43)));
//! assert!(!diag.ok);
//! assert_eq!(diag.line, Some(2));
//! assert!(diag.to_json().contains("\"phase\":\"typecheck\""));
//! ```

use crate::frontend::ast::Span;

/// Diagnóstico estructurado emitido por cualquiera de las fases del compilador `nokymac`.
#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub ok: bool,
    pub phase: String,
    pub file: String,
    pub message: String,
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub snippet: Option<String>,
}

impl Diagnostic {
    pub fn ok(file: &str, message: &str) -> Self {
        Self {
            ok: true,
            phase: "ok".into(),
            file: file.into(),
            message: message.into(),
            line: None,
            column: None,
            snippet: None,
        }
    }

    pub fn error(
        phase: &str,
        file: &str,
        message: String,
        source: Option<&str>,
        span: Option<&Span>,
    ) -> Self {
        let (line, column, snippet) = match (source, span) {
            (Some(src), Some(sp)) => {
                let (l, c, snip) = span_to_location(src, sp);
                (Some(l), Some(c), Some(snip))
            }
            _ => (None, None, None),
        };
        Self {
            ok: false,
            phase: phase.into(),
            file: file.into(),
            message,
            line,
            column,
            snippet,
        }
    }

    /// Formato legible para humanos con archivo:línea:columna y puntero visual.
    pub fn format_human(&self) -> String {
        if self.ok {
            return format!("✅ {}", self.message);
        }

        let loc = match (self.line, self.column) {
            (Some(l), Some(c)) => format!("{}:{}:{}", self.file, l, c),
            _ => self.file.clone(),
        };

        let mut out = format!("❌ [{}] {} — {}", self.phase, loc, self.message);
        if let (Some(snip), Some(col)) = (&self.snippet, self.column) {
            let caret_pad = " ".repeat(col.saturating_sub(1));
            out.push_str(&format!("\n  |\n  | {}\n  | {}^", snip, caret_pad));
        }
        out
    }

    /// Formato JSON determinista (AI-Ready) sin dependencias externas.
    pub fn to_json(&self) -> String {
        let line_json = self
            .line
            .map(|l| l.to_string())
            .unwrap_or_else(|| "null".into());
        let col_json = self
            .column
            .map(|c| c.to_string())
            .unwrap_or_else(|| "null".into());
        let snippet_json = match &self.snippet {
            Some(s) => format!("\"{}\"", escape_json(s)),
            None => "null".into(),
        };

        format!(
            "{{\"ok\":{},\"phase\":\"{}\",\"file\":\"{}\",\"message\":\"{}\",\"line\":{},\"column\":{},\"snippet\":{}}}",
            self.ok,
            escape_json(&self.phase),
            escape_json(&self.file),
            escape_json(&self.message),
            line_json,
            col_json,
            snippet_json
        )
    }
}

/// Convierte un rango de bytes (`Span`) a `(línea 1-based, columna 1-based, línea de texto)`.
pub fn span_to_location(source: &str, span: &Span) -> (usize, usize, String) {
    let mut offset = span.start.min(source.len());
    while offset > 0 && !source.is_char_boundary(offset) {
        offset -= 1;
    }
    let mut line = 1usize;
    let mut line_start = 0usize;

    for (idx, ch) in source.char_indices() {
        if idx >= offset {
            break;
        }
        if ch == '\n' {
            line += 1;
            line_start = idx + 1;
        }
    }

    let col = source[line_start..offset].chars().count() + 1;
    let line_end = source[line_start..]
        .find('\n')
        .map(|rel| line_start + rel)
        .unwrap_or(source.len());
    let snippet = source[line_start..line_end].trim_end_matches('\r').to_string();

    (line, col, snippet)
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}
