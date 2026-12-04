use super::openapi::RestEndpointDoc;
use super::stdlib_doc::StdlibCategory;
use crate::mcp::introspect::ModuleManifest;

fn esc_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn render_portal_html(
    manifests: &[ModuleManifest],
    endpoints: &[RestEndpointDoc],
    categories: &[StdlibCategory],
) -> String {
    let total_primitives: usize = categories.iter().map(|c| c.functions.len()).sum();

    let mut html = String::with_capacity(32768);
    html.push_str(
        r##"<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Nokyma API &amp; AI-First Contract Portal</title>
  <style>
    :root {
      --bg: #0b1020;
      --panel: #131b33;
      --panel-alt: #192342;
      --text: #e8eefc;
      --muted: #9fb0d6;
      --accent: #5eead4;
      --accent-2: #60a5fa;
      --warn: #fbbf24;
      --ok: #34d399;
      --border: #26345e;
    }
    * { box-sizing: border-box; }
    body {
      margin: 0;
      font-family: ui-sans-serif, system-ui, -apple-system, Segoe UI, Roboto, sans-serif;
      background: var(--bg);
      color: var(--text);
      line-height: 1.55;
    }
    header {
      padding: 2.5rem 1.5rem 1.75rem;
      border-bottom: 1px solid var(--border);
      background: linear-gradient(160deg, #0f172a 0%, #131b33 100%);
    }
    .container { max-width: 1180px; margin: 0 auto; padding: 0 1.25rem; }
    h1 { margin: 0 0 0.5rem; font-size: 1.95rem; letter-spacing: -0.02em; }
    h2 { margin-top: 2.25rem; border-bottom: 1px solid var(--border); padding-bottom: 0.45rem; }
    h3 { margin: 1.1rem 0 0.4rem; color: var(--accent); font-size: 1.05rem; }
    p.lead { margin: 0 0 1.1rem; color: var(--muted); max-width: 820px; }
    .nav-links { display: flex; flex-wrap: wrap; gap: 0.65rem; margin-top: 1rem; }
    .btn {
      display: inline-block;
      padding: 0.45rem 0.85rem;
      border-radius: 6px;
      background: var(--panel-alt);
      border: 1px solid var(--border);
      color: var(--accent);
      text-decoration: none;
      font-size: 0.88rem;
      font-weight: 600;
    }
    .btn:hover { border-color: var(--accent); }
    .stats {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(190px, 1fr));
      gap: 0.9rem;
      margin: 1.5rem 0;
    }
    .stat-card {
      background: var(--panel);
      border: 1px solid var(--border);
      border-radius: 8px;
      padding: 0.9rem 1.1rem;
    }
    .stat-num { font-size: 1.65rem; font-weight: 700; color: var(--accent); }
    .stat-label { font-size: 0.83rem; color: var(--muted); }
    .search-box {
      width: 100%;
      padding: 0.7rem 0.95rem;
      border-radius: 8px;
      border: 1px solid var(--border);
      background: var(--panel);
      color: var(--text);
      font-size: 0.95rem;
      margin-top: 0.5rem;
    }
    .card {
      background: var(--panel);
      border: 1px solid var(--border);
      border-radius: 8px;
      padding: 1rem 1.2rem;
      margin-bottom: 0.9rem;
    }
    .badge {
      display: inline-block;
      padding: 0.15rem 0.55rem;
      border-radius: 999px;
      font-size: 0.75rem;
      font-weight: 700;
      margin-right: 0.4rem;
    }
    .badge-pure { background: rgba(52,211,153,0.16); color: var(--ok); }
    .badge-cap { background: rgba(251,191,36,0.16); color: var(--warn); }
    .badge-method { background: rgba(96,165,250,0.2); color: var(--accent-2); font-family: monospace; }
    code, pre {
      font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
      font-size: 0.86rem;
    }
    pre {
      background: #090d1a;
      border: 1px solid var(--border);
      border-radius: 6px;
      padding: 0.75rem;
      overflow-x: auto;
      margin: 0.55rem 0 0;
    }
    table { width: 100%; border-collapse: collapse; margin-top: 0.6rem; font-size: 0.88rem; }
    th, td { text-align: left; padding: 0.5rem 0.65rem; border-bottom: 1px solid var(--border); }
    th { color: var(--muted); font-weight: 600; }
    footer {
      margin-top: 3rem;
      padding: 1.5rem;
      border-top: 1px solid var(--border);
      text-align: center;
      color: var(--muted);
      font-size: 0.84rem;
    }
  </style>
</head>
<body>
<header>
  <div class="container">
    <h1>Nokyma (<code>nokymac</code>) — API &amp; AI-First Contract Reference</h1>
    <p class="lead">
      Portal autogenerado desde el AST, el verificador de tipos lineales Perceus y la tabla de primitivas nativas.
      Diseñado simultáneamente para desarrolladores humanos y agentes LLM vía MCP.
    </p>
    <div class="nav-links">
      <a class="btn" href="#rest-api">REST OpenAPI 3.1 (PetShop CQRS)</a>
      <a class="btn" href="#modules">Módulos &amp; Contratos (.nk)</a>
      <a class="btn" href="#stdlib">Librería Estándar &amp; Ejemplos</a>
      <a class="btn" href="openapi.json">openapi.json</a>
      <a class="btn" href="llms.txt">llms.txt</a>
      <a class="btn" href="llms-full.txt">llms-full.txt (Contexto Completo IA)</a>
      <a class="btn" href="llm_training_examples.jsonl">llm_training_examples.jsonl (Corpus SFT/RAG)</a>
      <a class="btn" href="stdlib_reference.md">stdlib_reference.md</a>
      <a class="btn" href="rustdoc/nokymac/index.html">Compiler Internals (Rustdoc)</a>
    </div>
  </div>
</header>
<main class="container">
"##,
    );

    html.push_str(&format!(
        r#"  <div class="stats">
    <div class="stat-card"><div class="stat-num">{}</div><div class="stat-label">Endpoints REST + Schemas</div></div>
    <div class="stat-card"><div class="stat-num">{}</div><div class="stat-label">Módulos Nokyma Auditados</div></div>
    <div class="stat-card"><div class="stat-num">{}</div><div class="stat-label">Primitivas Documentadas + Ejemplos</div></div>
    <div class="stat-card"><div class="stat-num">SFT / RAG</div><div class="stat-label">llms-full.txt &amp; JSONL Ready</div></div>
  </div>
  <input id="filterInput" class="search-box" type="search" placeholder="Filtrar primitivas, parámetros, ejemplos, endpoints REST o capacidades (ej. pg_begin, ConfigCap, http_json, /pets, PURE_COMPUTATION)..." />
"#,
        endpoints.len(),
        manifests.len(),
        total_primitives
    ));

    // Section 1: OpenAPI REST Endpoints
    html.push_str("  <h2 id=\"rest-api\">1. Endpoints REST Autodescubiertos (OpenAPI 3.1 + Schemas)</h2>\n");
    for ep in endpoints {
        let auth_badge = if ep.requires_auth {
            "<span class=\"badge badge-cap\">X-Nokyma-Token HMAC</span>"
        } else {
            "<span class=\"badge badge-pure\">Público (CQRS Read / Health)</span>"
        };
        let codes: Vec<String> = ep.status_codes.iter().map(|c| c.to_string()).collect();
        html.push_str(&format!(
            "  <div class=\"card filterable\">\n    <span class=\"badge badge-method\">{}</span> <code>{}</code> {} <div style=\"color:var(--muted);font-size:0.83rem;margin-top:0.35rem;\">Handler: <code>{}</code> en <code>{}</code> · Respuestas HTTP: <code>[{}]</code></div>\n  </div>\n",
            esc_html(&ep.method),
            esc_html(&ep.path),
            auth_badge,
            esc_html(&ep.handler_fn),
            esc_html(&ep.source_file),
            codes.join(", ")
        ));
    }

    // Section 2: Nokyma Module Manifests
    html.push_str("  <h2 id=\"modules\">2. Manifiestos de Módulos, Documentación <code>///</code> y Contratos Liskov</h2>\n");
    for m in manifests {
        let badge = if m.pure_computation {
            "<span class=\"badge badge-pure\">PURE_COMPUTATION</span>".to_string()
        } else {
            format!(
                "<span class=\"badge badge-cap\">CAPABILITY_GATED: req=[{}] mint=[{}]</span>",
                esc_html(&m.capabilities_required.join(", ")),
                esc_html(&m.capabilities_minted.join(", "))
            )
        };
        html.push_str(&format!(
            "  <div class=\"card filterable\">\n    <h3><code>{}</code></h3>\n    <div>{}</div>\n    <pre>{}</pre>\n  </div>\n",
            esc_html(&m.file),
            badge,
            esc_html(&m.to_compact_text_with_docs())
        ));
    }

    // Section 3: Stdlib Reference with Named Params, Summaries & Verified Examples
    html.push_str("  <h2 id=\"stdlib\">3. Referencia de Librería Estándar (Parámetros Nombrados + Ejemplos Compilados)</h2>\n");
    for cat in categories {
        html.push_str(&format!(
            "  <div class=\"card filterable\">\n    <h3>{}</h3>\n    <div style=\"color:var(--muted);font-size:0.88rem;margin-bottom:0.7rem;\">{}</div>\n    <table>\n      <thead><tr><th>Firma y Ejemplo</th><th>Comportamiento y Memoria Perceus</th></tr></thead>\n      <tbody>\n",
            esc_html(cat.title),
            esc_html(cat.description)
        ));
        for f in &cat.functions {
            let ex_block = if f.example.is_empty() {
                String::new()
            } else {
                format!(
                    "<details style=\"margin-top:0.35rem;\"><summary style=\"cursor:pointer;color:var(--accent);font-size:0.8rem;\">Ejemplo .nk verificado</summary><pre>{}</pre></details>",
                    esc_html(f.example)
                )
            };
            html.push_str(&format!(
                "        <tr class=\"filterable-row\"><td><code>{}</code>{}</td><td><div>{}</div><div style=\"color:var(--muted);font-size:0.8rem;margin-top:0.25rem;\">{}</div></td></tr>\n",
                esc_html(&f.signature),
                ex_block,
                esc_html(f.summary),
                esc_html(f.linear_note)
            ));
        }
        html.push_str("      </tbody>\n    </table>\n  </div>\n");
    }

    html.push_str(
        r#"</main>
<footer>
  Generado automáticamente por <code>nokymac doc</code> · Arquitectura AI-First con Memoria Lineal Perceus y Seguridad Basada en Capacidades.
</footer>
<script>
  const input = document.getElementById('filterInput');
  input.addEventListener('input', () => {
    const q = input.value.trim().toLowerCase();
    document.querySelectorAll('.filterable').forEach(card => {
      const text = card.textContent.toLowerCase();
      card.style.display = (!q || text.includes(q)) ? '' : 'none';
    });
  });
</script>
</body>
</html>
"#,
    );

    html
}
