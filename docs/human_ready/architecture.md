# Arquitectura del Compilador y Runtime AI-Native (`nokymac` Fase 2)

`nokymac` es un compilador multi-pasada, motor de ejecución y servidor **MCP (Model Context Protocol)** escrito en Rust con **cero dependencias pesadas** (`logos` y `serde` únicamente), estructurado en módulos pequeños y desacoplados listos para extraerse en repositorios independientes.

---

## 1. Pipeline Completo

```mermaid
flowchart TD
    SRC["Archivos fuente .nk<br/>(import multi-archivo)"] --> LOADER["1. Module Loader<br/>src/frontend/loader.rs"]
    LOADER --> LEX["2. Lexer + String Unescape<br/>src/frontend/lexer.rs"]
    LEX --> PARSER["3. Parser LL(1)<br/>src/frontend/parser/<br/>(fn, task, struct, type, interface, impl)"]
    PARSER --> AST["AST Serializable<br/>src/frontend/ast.rs"]
    AST --> TC["4. Type Checker + Interfaces Liskov<br/>+ Linealidad + Share-Nothing<br/>src/semantic/typecheck/"]
    TC -- "inspect / MCP" --> MCP["Introspección AI-First & Servidor MCP<br/>src/mcp/ (introspect.rs, server.rs)"]
    TC -- "Error" --> DIAG["Diagnósticos Humanos / --json<br/>src/diagnostics.rs"]
    TC -- "Válido ✅" --> LOWER["5. Lowering + Herencia de Contratos<br/>src/ir/lower/"]
    LOWER --> PERCEUS["6. Optimizador Perceus<br/>src/ir/perceus.rs<br/>(Dup / Drop RAII / Move In-Place)"]
    PERCEUS --> BCC["7. Bytecode Compiler<br/>src/runtime/bytecode/compiler.rs"]
    BCC --> BCVM["8a. Bytecode VM + VmLimits<br/>src/runtime/bytecode/vm.rs"]
    PERCEUS --> IRVM["8b. VM IR de Referencia (--ir)<br/>src/runtime/vm/"]
    BCVM --> STDLIB["9. Runtime Host & Protocolos por Capacidades<br/>src/stdlib/ (caps, crypto, security, tensor, fs, json, kv_tx, http, queue, protocols)"]
    IRVM --> STDLIB
```

---

## 2. Mapa Modular del Código Fuente (`src/`)

### Frontend (`src/frontend/`)
- `loader.rs`: resolución determinista de `import "ruta.nk"`, grafos diamante y detección de ciclos.
- `lexer.rs`: tokenizador `logos` con des-escapado estándar de literales de texto (`\"`, `\\`, `\n`, `\r`, `\t`).
- `ast.rs` y `parser/` (`mod.rs`, `decl.rs`, `stmt.rs`, `expr.rs`): soporte completo para `interface`, `impl [Interfaz for] Tipo`, tipos refinados, ADTs y pipelines `|> Tipo::metodo(...)`.

### Semántica e Interfaces (`src/semantic/typecheck/`)
- `mod.rs`, `stmt.rs`, `expr.rs`, `builtins_check.rs`: tipado estático de código de usuario y las >50 primitivas de `src/stdlib/`.
- `interfaces.rs`: verificación de cobertura de `interface`, sustitución de `Self`, validación estricta de calificadores `unique`/`borrow` y **herencia automática de contratos `requires`/`ensures` (Liskov)**.
- `linearity.rs`, `match_check.rs`, `captures.rs`: propiedad lineal *use-after-move*, exhaustividad de `match` (incluyendo ADTs nativos `EnvelopeResult`, `HttpResult`, `HttpInbound`, `QueueLease`) y aislamiento Share-Nothing.

### IR y Perceus (`src/ir/`)
- `lower/mod.rs`, `lower/interfaces.rs`, `lower/contracts.rs`: resolución estática de `instancia.metodo(...)` y `Tipo::metodo(...)` a símbolos canónicos `Tipo__metodo` (cero overhead de vtable) e inyección recursiva de contratos.
- `perceus.rs`: análisis de *liveness* inverso que impulsa tanto la **reutilización in-place de `Matrix`** (`MoveVar`) como el **rollback/limpieza automática de recursos lineales** (`PERCEUS_DROP` sobre `KvTx`, `HttpReply` y `QueueMsg`).

### Backends de Ejecución (`src/runtime/`)
- `bytecode/` (`opcodes.rs`, `compiler.rs`, `vm.rs`): compilador de bytecode, desensamblador `disasm` y `BytecodeVm` con cuotas `VmLimits` (`max_steps`, `max_collection_items`) propagadas a hilos hijos.
- `vm/` (`mod.rs`, `ops.rs`, `builtins.rs`, `match_eval.rs`, `concurrency.rs`): VM IR de referencia con paridad 100% verificada en [`tests/common/mod.rs`](../../tests/common/mod.rs).

### Módulos de Plataforma y Protocolos (`src/stdlib/`) — *Listos para Extracción Multi-Repo*
| Módulo | Responsabilidad (Futuro Crate) |
| :--- | :--- |
| `caps.rs` | `FsCap` (anti-*traversal* y *read-only*), `NetCap` (*allowlist* `host:*`) y `EnvCap` (*allowlist* de variables de entorno). |
| `crypto.rs` & `security.rs` | `SHA-256` (FIPS 180-4), `HMAC-SHA256` (RFC 2104), `constant_time_eq` y sobres `seal_envelope` / `verify_envelope` (`nokyma-sec`). |
| `tensor.rs` | Motor `Matrix` 2D `f64` contiguo con `matmul` cache-friendly y reutilización *in-place* Perceus (`nokyma-tensor`). |
| `fs.rs` & `json.rs` | Escritura atómica en disco confinada por `FsCap` y parser/serializador JSON RFC 8259 canónico + arrays (`nokyma-fs`, `nokyma-json`). |
| `kv_tx.rs` | `KvStore` y transacción lineal `unique KvTx` con `ROLLBACK` automático en `Drop` (`nokyma-kv`). |
| `postgres/` (`wire.rs`, `scram.rs`, `mod.rs`) | Driver nativo PostgreSQL v3.0 con `SCRAM-SHA-256`, consultas parametrizadas (`$1..$n`) y transacción lineal `unique PgTx` con `ROLLBACK` automático en `PERCEUS_DROP` (`nokyma-postgres`). |
| `mongodb/` (`bson.rs`, `mod.rs`) | Driver nativo MongoDB `OP_MSG` (`opCode=2013`) + codificador/decodificador `BSON` para proyecciones CQRS idempotentes (`nokyma-mongodb`). |
| `http.rs` | Cliente y servidor HTTP/1.1 (`GET`/`POST`/`PUT`/`DELETE`) sobre `std::net` con `unique HttpReply` auto-500 en `Drop` (`nokyma-http`). |
| `queue.rs` | Cola multi-agente (`QueueCap` + `unique QueueMsg`) con auto-reencolado en `Drop` y *Dead-Letter Queue* (`nokyma-queue`). |
| `protocols.rs` | Adaptadores `SftpCap` (con sidecar `.sha256`) y `EmailCap` anti-exfiltración y anti-CRLF (`nokyma-sftp`, `nokyma-email`). |

### Servidor MCP Nativo (`src/mcp/`) y Generador de API Docs (`src/docgen/`)
- `mcp/introspect.rs`: genera el Manifiesto AI-First (`capabilities_required`, `capabilities_minted`, `pure_computation`, `interfaces`, `types`, `functions`) eliminando cuerpos y comentarios para ahorrar tokens y neutralizar *prompt-injection*.
- `mcp/server.rs`: servidor JSON-RPC 2.0 sobre `stdio` (`nokymac mcp`) exponiendo `nokyma_check`, `nokyma_inspect`, `nokyma_run` y `nokyma_disasm`.
- `docgen/` (`stdlib_doc.rs`, `openapi.rs`, `html.rs`, `mod.rs`): subcomando `nokymac doc` que autodescubre endpoints REST desde el AST para emitir **OpenAPI 3.1.0**, referencias Markdown y el portal interactivo HTML publicado vía GitHub Actions en GitHub Pages.
