//! Generador de artefactos nativos de contexto y entrenamiento para LLMs (`llms.txt`, `llms-full.txt` y `llm_training_examples.jsonl`).

use super::openapi::RestEndpointDoc;
use super::stdlib_doc::StdlibCategory;
use crate::mcp::introspect::ModuleManifest;
use crate::stdlib::json::escape_json_str;

/// Genera el índice estándar `llms.txt` para enrutamiento rápido de agentes y crawlers IA.
pub fn render_llms_txt(
    modules_count: usize,
    primitives_count: usize,
    endpoints_count: usize,
    jsonl_examples_count: usize,
) -> String {
    format!(
        "# Nokyma (nokymac) — AI-First Systems Language & Runtime\n\n\
> Lenguaje de programación pensado para agentes LLM y auditable por humanos: memoria lineal Perceus sin GC ni lifetimes manuales, contratos Liskov en interfaces, seguridad por capacidades Zero-Trust (`FsCap`, `NetCap`, `EnvCap`, `ConfigCap`, `PgCap`, `MongoCap`), drivers nativos PostgreSQL v3.0 + MongoDB CQRS y servidor MCP integrado.\n\n\
## Archivos de Contexto y Entrenamiento Autogenerados\n\n\
- [llms-full.txt](llms-full.txt): Contexto completo en un solo archivo (reglas del lenguaje + {primitives_count} primitivas con ejemplos compilados + {modules_count} manifiestos de módulos).\n\
- [llm_training_examples.jsonl](llm_training_examples.jsonl): Corpus SFT / Few-Shot RAG con {jsonl_examples_count} pares verificados por el compilador `nokymac`.\n\
- [openapi.json](openapi.json): Especificación OpenAPI 3.1.0 con `components.schemas` tipados ({endpoints_count} endpoints REST).\n\
- [stdlib_reference.md](stdlib_reference.md): Referencia detallada de la librería estándar con parámetros nombrados y ejemplos `.nk`.\n\
- [modules_reference.md](modules_reference.md): Contratos, tipos refinados y perfiles de capacidades de módulos de referencia.\n"
    )
}

/// Genera `llms-full.txt` consolidando reglas sintácticas, semántica Perceus, catálogo completo de primitivas con ejemplos y contratos de módulos.
pub fn render_llms_full_txt(
    categories: &[StdlibCategory],
    manifests: &[ModuleManifest],
    endpoints: &[RestEndpointDoc],
) -> String {
    let mut out = String::with_capacity(65536);
    out.push_str("# NOKYMA (nokymac) — COMPLETE LLM REFERENCE & VERIFIED CODEBOOK\n\n");
    out.push_str("## 1. Reglas Invariantes para Generar Código Nokyma (.nk) sin Errores\n");
    out.push_str("1. CERO punto y coma (`;`): las sentencias se separan por salto de línea.\n");
    out.push_str("2. Inmutabilidad por defecto (`let x = 1`); usa `let mut` para reasignar o `.push(...)` y `let _ = expr` para descartar escalares (prohibido descartar tipos `unique`).\n");
    out.push_str("3. Tipos refinados usan la variable implícita `value`: `type Positivo = Float where value > 0.0`.\n");
    out.push_str("4. Recursos lineales Perceus (`unique PgTx`, `unique KvTx`, `unique HttpReply`, `unique QueueMsg`, `unique Matrix`): un `return` temprano sin `commit`/`respond`/`ack` dispara `PERCEUS_DROP` ejecutando `ROLLBACK` SQL/KV, HTTP 500 o reencolado automático.\n");
    out.push_str("5. Respuestas HTTP/JSON tipadas: usa siempre `reply |> http_json(status, MiStruct { ... })` sin cadenas JSON escapadas a mano.\n");
    out.push_str("6. Configuración CI/CD multi-stage: usa `ConfigCap` (`default.json` + `<stage>.json`) para parámetros por entorno y `EnvCap` exclusivamente para secretos.\n\n");

    out.push_str("## 2. Catálogo Completo de Primitivas Stdlib (Firmas Nombradas + Ejemplos Compilados)\n\n");
    for cat in categories {
        out.push_str(&format!("### {}\n{}\n\n", cat.title, cat.description));
        for f in &cat.functions {
            out.push_str(&format!("#### `{}`\n", f.signature));
            out.push_str(&format!("- **Memoria/Propiedad:** {}\n", f.linear_note));
            out.push_str(&format!("- **Comportamiento:** {}\n", f.summary));
            out.push_str("```nokyma\n");
            out.push_str(f.example);
            out.push_str("\n```\n\n");
        }
    }

    if !endpoints.is_empty() {
        out.push_str("## 3. Rutas HTTP/1.1 REST Autodescubiertas\n\n");
        for ep in endpoints {
            out.push_str(&format!(
                "- `{} {}` -> códigos `{:?}`, auth_hmac=`{}` (`{}`)\n",
                ep.method, ep.path, ep.status_codes, ep.requires_auth, ep.source_file
            ));
        }
        out.push('\n');
    }

    out.push_str("## 4. Manifiestos de Módulos de Referencia (.nk)\n\n");
    for m in manifests {
        out.push_str(&format!("### {}\n```nokyma\n{}```\n\n", m.file, m.to_compact_text_with_docs()));
    }

    out
}

/// Genera `llm_training_examples.jsonl` (un objeto JSON RFC 8259 por línea) listo para fine-tuning SFT o indexación vectorial RAG.
pub fn render_training_jsonl(
    categories: &[StdlibCategory],
    module_sources: &[(ModuleManifest, String)],
) -> (String, usize) {
    let mut lines = Vec::new();

    for cat in categories {
        for f in &cat.functions {
            let prompt = format!(
                "Escribe código válido en Nokyma (.nk) que demuestre el uso correcto de `{}`. {}",
                f.signature, f.summary
            );
            let row = format!(
                "{{\"category\":{},\"code\":{},\"instruction\":{},\"kind\":\"stdlib_primitive\",\"linear_semantics\":{},\"signature\":{},\"symbol\":{}}}",
                escape_json_str(cat.title),
                escape_json_str(f.example),
                escape_json_str(&prompt),
                escape_json_str(f.linear_note),
                escape_json_str(&f.signature),
                escape_json_str(&f.name)
            );
            lines.push(row);
        }
    }

    for (manifest, full_code) in module_sources {
        let caps_joined = if manifest.pure_computation {
            "PURE_COMPUTATION".to_string()
        } else {
            format!(
                "required=[{}], minted=[{}]",
                manifest.capabilities_required.join(", "),
                manifest.capabilities_minted.join(", ")
            )
        };
        let prompt = format!(
            "Implementa en Nokyma (.nk) el módulo `{}` cumpliendo el perfil de seguridad `{}` y su contrato:\n{}",
            manifest.file,
            caps_joined,
            manifest.to_compact_text()
        );
        let row = format!(
            "{{\"category\":\"verified_reference_module\",\"code\":{},\"instruction\":{},\"kind\":\"full_module\",\"linear_semantics\":{},\"signature\":{},\"symbol\":{}}}",
            escape_json_str(full_code.trim()),
            escape_json_str(&prompt),
            escape_json_str(&caps_joined),
            escape_json_str(manifest.to_compact_text().trim()),
            escape_json_str(&manifest.file)
        );
        lines.push(row);
    }

    let count = lines.len();
    let mut joined = lines.join("\n");
    joined.push('\n');
    (joined, count)
}
