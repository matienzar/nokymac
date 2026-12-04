# Arquitectura del Compilador y Runtime AI-Native (`nokymac` Fase 3)

`nokymac` es un compilador multi-pasada, motor de ejecución, verificador de documentación ejecutable y servidor **MCP (Model Context Protocol)** escrito en Rust con **cero dependencias pesadas** (`logos` y `serde` únicamente), documentado íntegramente con Rustdoc (`cargo doc --no-deps`) y estructurado en módulos pequeños listos para extraerse en repositorios independientes.

---

## 1. Pipeline Completo

```mermaid
flowchart TD
    SRC["Archivos fuente .nk<br/>(import + doc-comments ///)"] --> LOADER["1. Module Loader<br/>src/frontend/loader.rs"]
    LOADER --> LEX["2. Lexer + DocComment ///<br/>src/frontend/lexer.rs"]
    LEX --> PARSER["3. Parser LL(1)<br/>src/frontend/parser/<br/>(fn, task, struct, type, interface, impl, let _ =)"]
    PARSER --> AST["AST Serializable + Docs<br/>src/frontend/ast.rs"]
    AST --> TC["4. Type Checker + Interfaces Liskov<br/>+ Linealidad + Share-Nothing<br/>src/semantic/typecheck/"]
    TC -- "inspect / MCP" --> MCP["Introspección AI-First & Servidor MCP<br/>src/mcp/ (introspect.rs, server.rs)"]
    TC -- "nokymac doc" --> DOCGEN["Doctests .nk + OpenAPI 3.1 Schemas + Corpus JSONL<br/>src/docgen/ (doctest, openapi, llm_corpus, html)"]
    TC -- "Error" --> DIAG["Diagnósticos Humanos / --json<br/>src/diagnostics.rs"]
    TC -- "Válido ✅" --> LOWER["5. Lowering + Herencia de Contratos<br/>src/ir/lower/"]
    LOWER --> PERCEUS["6. Optimizador Perceus<br/>src/ir/perceus.rs<br/>(Dup / Drop RAII / Move In-Place)"]
    PERCEUS --> BCC["7. Bytecode Compiler<br/>src/runtime/bytecode/compiler.rs"]
    BCC --> BCVM["8a. Bytecode VM + VmLimits<br/>src/runtime/bytecode/vm.rs"]
    PERCEUS --> IRVM["8b. VM IR de Referencia (--ir)<br/>src/runtime/vm/"]
    BCVM --> STDLIB["9. Runtime Host & Protocolos por Capacidades<br/>src/stdlib/ (caps, config, json_doc, postgres, mongodb, http, ...)"]
    IRVM --> STDLIB
```

---

## 2. Mapa Modular del Código Fuente (`src/`)

### Frontend (`src/frontend/`)
- `loader.rs`: resolución determinista de `import "ruta.nk"`, grafos diamante y detección de ciclos.
- `lexer.rs`: tokenizador `logos` con literales des-escapados y captura estructurada de `Token::DocComment` (`///`).
- `ast.rs` y `parser/` (`mod.rs`, `decl.rs`, `stmt.rs`, `expr.rs`): soporte completo para `interface`, `impl [Interfaz for] Tipo`, descarte `let _ = expr`, tipos refinados, ADTs y pipelines `|>`.

### Semántica e Interfaces (`src/semantic/typecheck/`)
- `mod.rs`, `stmt.rs`, `expr.rs`, `builtins_check.rs`: tipado estático de código de usuario, polimorfismo seguro `http_json` (`Struct | List[Struct]`), bloqueo de descarte `let _ =` sobre tipos `unique` y verificación de las 138 primitivas de `src/stdlib/`.
- `interfaces.rs`: verificación de cobertura de `interface`, sustitución de `Self`, validación estricta `unique`/`borrow` y **herencia automática de contratos `requires`/`ensures` (Liskov)**.
- `linearity.rs`, `match_check.rs`, `captures.rs`: propiedad lineal *use-after-move*, exhaustividad de `match` (incluyendo ADTs nativos `JsonParseResult`, `EnvelopeResult`, `HttpResult`, `HttpInbound`, `QueueLease`) y aislamiento Share-Nothing.

### IR y Perceus (`src/ir/`)
- `lower/mod.rs`, `lower/interfaces.rs`, `lower/contracts.rs`: resolución estática a símbolos canónicos `Tipo__metodo` (cero vtable) e inyección recursiva de contratos.
- `perceus.rs`: análisis de *liveness* inverso que impulsa tanto la **reutilización in-place de `Matrix`** (`MoveVar`) como el **rollback/limpieza automática de recursos lineales** (`PERCEUS_DROP` sobre `PgTx`, `KvTx`, `HttpReply` y `QueueMsg`).

### Backends de Ejecución (`src/runtime/`)
- `bytecode/` (`opcodes.rs`, `compiler.rs`, `vm.rs`): compilador de bytecode, desensamblador `disasm` y `BytecodeVm` con cuotas `VmLimits` (`max_steps`, `max_collection_items`) propagadas a hilos hijos.
- `vm/` (`mod.rs`, `ops.rs`, `builtins.rs`, `match_eval.rs`, `concurrency.rs`): VM IR de referencia con paridad 100% verificada en [`tests/common/mod.rs`](../../tests/common/mod.rs).

### Módulos de Plataforma y Protocolos (`src/stdlib/`) — *Listos para Extracción Multi-Repo*
| Módulo | Responsabilidad (Futuro Crate) |
| :--- | :--- |
| `caps.rs` | `FsCap` (anti-*traversal* y *read-only*), `NetCap` (*allowlist* `host:*`), `EnvCap` y `NativeHandle::JsonDoc`. |
| `config.rs` | `ConfigCap`: fusión jerárquica CI/CD (`default.json` + `<stage>.json` + overrides `NOKYMA_CFG__*` vía `EnvCap`) y validador `check-config` (`nokyma-config`). |
| `json_doc.rs` & `json.rs` | Motor `JsonDoc` (`Arc<JsonVal>`) de **pasada única** (`json_parse` + `jdoc_*` en `O(log K)` / `O(1)` con cero re-parseo) y serializador RFC 8259 canónico (`nokyma-json`). |
| `docs_catalog.rs` | Metadatos semánticos de parámetros y ejemplos `.nk` compilables de las 138 primitivas de la plataforma. |
| `crypto.rs` & `security.rs` | `SHA-256` (FIPS 180-4), `HMAC-SHA256` (RFC 2104), `constant_time_eq` y sobres `seal_envelope` / `verify_envelope` (`nokyma-sec`). |
| `tensor.rs` | Motor `Matrix` 2D `f64` contiguo con `matmul` cache-friendly y reutilización *in-place* Perceus (`nokyma-tensor`). |
| `fs.rs` & `kv_tx.rs` | Escritura atómica en disco (`FsCap`) y transacción lineal `unique KvTx` con `ROLLBACK` automático en `Drop` (`nokyma-fs`, `nokyma-kv`). |
| `postgres/` (`wire.rs`, `scram.rs`, `mod.rs`) | Driver nativo PostgreSQL v3.0 con `SCRAM-SHA-256`, consultas directas a memoria `pg_query_doc` / `pg_tx_query_doc` (`JsonDoc`) y `unique PgTx` con `ROLLBACK` en `Drop` (`nokyma-postgres`). |
| `mongodb/` (`bson.rs`, `mod.rs`) | Driver nativo MongoDB `OP_MSG` (`opCode=2013`) + `BSON` para proyecciones CQRS idempotentes (`nokyma-mongodb`). |
| `http.rs` | Cliente y servidor HTTP/1.1 con respuesta tipada `http_json` (`Struct | List[Struct]`) y `unique HttpReply` auto-500 en `Drop` (`nokyma-http`). |
| `queue.rs` & `protocols.rs` | Cola multi-agente (`QueueCap` + `unique QueueMsg` + DLQ), `SftpCap` (`.sha256`) y `EmailCap` anti-exfiltración (`nokyma-queue`, `nokyma-sftp`, `nokyma-email`). |

### Servidor MCP Nativo (`src/mcp/`) y Generador de API Docs + Corpus LLM (`src/docgen/`)
- `mcp/introspect.rs` & `mcp/server.rs`: Manifiesto AI-First (sin comentarios por defecto, `--with-docs` opcional) y servidor JSON-RPC 2.0 sobre `stdio`.
- `docgen/` (`doctest.rs`, `stdlib_doc.rs`, `openapi.rs`, `llm_corpus.rs`, `html.rs`, `mod.rs`): compila todos los ejemplos ```` ```nokyma ```` de `///`, extrae `components.schemas` reales hacia **OpenAPI 3.1.0**, y genera el portal HTML junto al corpus `llms.txt`, `llms-full.txt` y `llm_training_examples.jsonl`.
