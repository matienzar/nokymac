use crate::frontend::ast::*;
use crate::stdlib::json::escape_json_str;
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct RestEndpointDoc {
    pub method: String,
    pub path: String,
    pub requires_auth: bool,
    pub status_codes: Vec<i64>,
    pub source_file: String,
    pub handler_fn: String,
}

/// Analiza estáticamente el AST de módulos Nokyma para descubrir rutas HTTP/1.1 REST
/// (`metodo == "GET"`, `ruta == "/pets"`, `str_starts_with(ruta, "/pets/")`, `http_respond(reply, code, ...)`),
/// generando una especificación OpenAPI 3.1.0 determinista sin anotaciones mágicas.
pub fn extract_endpoints_from_program(file: &str, prog: &Program) -> Vec<RestEndpointDoc> {
    let mut out = Vec::new();
    for decl in &prog.declarations {
        if let TopLevelDecl::Fn(f) = &decl.node {
            let mut auth_seen = false;
            scan_block_routes(file, &f.name, &f.body, &mut auth_seen, &mut out);
        }
    }
    out
}

fn scan_block_routes(
    file: &str,
    fn_name: &str,
    block: &Block,
    auth_seen: &mut bool,
    out: &mut Vec<RestEndpointDoc>,
) {
    for stmt in &block.statements {
        match &stmt.node {
            Statement::Expr(e) | Statement::Let { value: e, .. } | Statement::Return(Some(e)) => {
                scan_expr_routes(file, fn_name, e, auth_seen, out);
            }
            Statement::While { condition, body } => {
                scan_expr_routes(file, fn_name, condition, auth_seen, out);
                scan_block_routes(file, fn_name, body, auth_seen, out);
            }
            Statement::Sync(inner) => scan_block_routes(file, fn_name, inner, auth_seen, out),
            _ => {}
        }
    }
}

fn scan_expr_routes(
    file: &str,
    fn_name: &str,
    expr: &Expr,
    auth_seen: &mut bool,
    out: &mut Vec<RestEndpointDoc>,
) {
    match expr {
        Expr::If {
            condition,
            then_branch,
            else_branch,
        } => {
            if expr_mentions_auth_guard(condition) {
                let mut codes = Vec::new();
                collect_status_codes_block(then_branch, &mut codes);
                if codes.contains(&401) {
                    *auth_seen = true;
                }
            }
            if let Some((method, path)) = match_route_condition(condition) {
                // Omitir rutas internas de control de test como /__shutdown en el contrato público si empieza por /__
                if !path.starts_with("/__") {
                    let mut codes = Vec::new();
                    collect_status_codes_block(then_branch, &mut codes);
                    if *auth_seen && !codes.contains(&401) {
                        codes.push(401);
                    }
                    if codes.is_empty() {
                        codes.push(200);
                    }
                    codes.sort_unstable();
                    codes.dedup();
                    out.push(RestEndpointDoc {
                        method,
                        path,
                        requires_auth: *auth_seen,
                        status_codes: codes,
                        source_file: file.to_string(),
                        handler_fn: fn_name.to_string(),
                    });
                }
            }
            scan_block_routes(file, fn_name, then_branch, auth_seen, out);
            if let Some(eb) = else_branch {
                scan_block_routes(file, fn_name, eb, auth_seen, out);
            }
        }
        Expr::Match { target, arms } => {
            scan_expr_routes(file, fn_name, target, auth_seen, out);
            for arm in arms {
                let mut branch_auth = *auth_seen;
                scan_expr_routes(file, fn_name, &arm.body, &mut branch_auth, out);
            }
        }
        Expr::Block(b) => scan_block_routes(file, fn_name, b, auth_seen, out),
        _ => {}
    }
}

fn expr_mentions_auth_guard(expr: &Expr) -> bool {
    match expr {
        Expr::Unary { operand, .. } => expr_mentions_auth_guard(operand),
        Expr::Call { callee, .. } => {
            matches!(&**callee, Expr::Variable(v) if v == "constant_time_eq" || v == "verify_envelope")
        }
        _ => false,
    }
}

fn match_route_condition(cond: &Expr) -> Option<(String, String)> {
    if let Expr::Binary {
        op: BinaryOp::And,
        left,
        right,
    } = cond
    {
        if let (Some(method), Some(path)) = (extract_http_method(left), extract_http_path(right)) {
            return Some((method, path));
        }
        if let (Some(method), Some(path)) = (extract_http_method(right), extract_http_path(left)) {
            return Some((method, path));
        }
    }
    None
}

fn extract_http_method(expr: &Expr) -> Option<String> {
    if let Expr::Binary {
        op: BinaryOp::Eq,
        left,
        right,
    } = expr
    {
        match (&**left, &**right) {
            (Expr::Variable(_), Expr::Literal(Literal::String(m)))
            | (Expr::Literal(Literal::String(m)), Expr::Variable(_))
                if matches!(m.as_str(), "GET" | "POST" | "PUT" | "DELETE" | "PATCH") =>
            {
                return Some(m.clone());
            }
            _ => {}
        }
    }
    None
}

fn extract_http_path(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Binary {
            op: BinaryOp::Eq,
            left,
            right,
        } => match (&**left, &**right) {
            (Expr::Variable(_), Expr::Literal(Literal::String(p)))
            | (Expr::Literal(Literal::String(p)), Expr::Variable(_))
                if p.starts_with('/') =>
            {
                Some(p.clone())
            }
            _ => None,
        },
        Expr::Call { callee, args } => {
            if matches!(&**callee, Expr::Variable(v) if v == "str_starts_with") {
                if let Some(Expr::Literal(Literal::String(prefix))) = args.get(1) {
                    if prefix.starts_with('/') && prefix.ends_with('/') {
                        return Some(format!("{}{{id}}", prefix));
                    }
                }
            }
            None
        }
        _ => None,
    }
}

fn collect_status_codes_block(block: &Block, codes: &mut Vec<i64>) {
    for stmt in &block.statements {
        match &stmt.node {
            Statement::Let { value: e, .. }
            | Statement::Expr(e)
            | Statement::Return(Some(e))
            | Statement::Assignment { value: e, .. } => collect_status_codes_expr(e, codes),
            Statement::While { body, .. } | Statement::Sync(body) => {
                collect_status_codes_block(body, codes)
            }
            _ => {}
        }
    }
}

fn collect_status_codes_expr(expr: &Expr, codes: &mut Vec<i64>) {
    match expr {
        Expr::Call { callee, args } => {
            if let Expr::Variable(name) = &**callee {
                if name == "http_respond" {
                    if let Some(Expr::Literal(Literal::Int(code))) = args.get(1) {
                        codes.push(*code);
                    }
                } else if name == "responder_cmd" {
                    // Comandos CRUD estándar devuelven 200/201 o errores de validación 400/404
                    codes.extend_from_slice(&[200, 201, 400, 404]);
                }
            }
            for a in args {
                collect_status_codes_expr(a, codes);
            }
        }
        Expr::If {
            then_branch,
            else_branch,
            ..
        } => {
            collect_status_codes_block(then_branch, codes);
            if let Some(eb) = else_branch {
                collect_status_codes_block(eb, codes);
            }
        }
        Expr::Block(b) => collect_status_codes_block(b, codes),
        Expr::Match { arms, .. } => {
            for arm in arms {
                collect_status_codes_expr(&arm.body, codes);
            }
        }
        _ => {}
    }
}

pub fn render_openapi_json(endpoints: &[RestEndpointDoc]) -> String {
    let mut by_path: BTreeMap<String, Vec<&RestEndpointDoc>> = BTreeMap::new();
    for ep in endpoints {
        by_path.entry(ep.path.clone()).or_default().push(ep);
    }

    let mut path_entries = Vec::new();
    for (path, ops) in &by_path {
        let mut op_entries = Vec::new();
        for op in ops {
            let method_lc = op.method.to_ascii_lowercase();
            let has_id_param = path.contains("{id}");
            let params_json = if has_id_param {
                "[{\"in\":\"path\",\"name\":\"id\",\"required\":true,\"schema\":{\"type\":\"string\"}}]"
            } else {
                "[]"
            };
            let sec_json = if op.requires_auth {
                "[{\"NokymaHmacToken\":[]}]"
            } else {
                "[]"
            };
            let req_body = if matches!(op.method.as_str(), "POST" | "PUT" | "PATCH") {
                ",\"requestBody\":{\"content\":{\"application/json\":{\"schema\":{\"type\":\"object\"}}},\"required\":true}"
            } else {
                ""
            };

            let resp_entries: Vec<String> = op
                .status_codes
                .iter()
                .map(|c| {
                    let desc = match c {
                        200 => "OK (JSON canónico)",
                        201 => "Recurso creado en PostgreSQL + registrado en Transactional Outbox",
                        400 => "Violación de contrato o tipo refinado (PgTx revertida vía Perceus Drop)",
                        401 => "Token X-Nokyma-Token ausente o inválido",
                        404 => "Recurso no encontrado en proyección CQRS MongoDB",
                        _ => "Respuesta HTTP",
                    };
                    format!(
                        "{}: {{\"description\":{}}}",
                        escape_json_str(&c.to_string()),
                        escape_json_str(desc)
                    )
                })
                .collect();

            let summary = format!(
                "{} {} (handler `{}` en `{}`)",
                op.method, op.path, op.handler_fn, op.source_file
            );
            op_entries.push(format!(
                "    {}: {{\"parameters\":{}{},\"responses\":{{{}}},\"security\":{},\"summary\":{}}}",
                escape_json_str(&method_lc),
                params_json,
                req_body,
                resp_entries.join(", "),
                sec_json,
                escape_json_str(&summary)
            ));
        }
        path_entries.push(format!(
            "  {}: {{\n{}\n  }}",
            escape_json_str(path),
            op_entries.join(",\n")
        ));
    }

    format!(
        "{{\n  \"openapi\": \"3.1.0\",\n  \"info\": {{\n    \"title\": \"Nokyma PetShop CQRS + Outbox REST API\",\n    \"version\": \"1.0.0\",\n    \"description\": \"Especificación OpenAPI 3.1 autogenerada por `nokymac doc` mediante análisis estático del AST Nokyma (PostgreSQL Write + Outbox -> MongoDB CQRS Read).\"\n  }},\n  \"components\": {{\n    \"securitySchemes\": {{\n      \"NokymaHmacToken\": {{\n        \"type\": \"apiKey\",\n        \"in\": \"header\",\n        \"name\": \"X-Nokyma-Token\"\n      }}\n    }}\n  }},\n  \"paths\": {{\n{}\n  }}\n}}\n",
        path_entries.join(",\n")
    )
}
