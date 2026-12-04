# Nokyma (`nokymac` — Fases 1, 2, 3 y 4 Completadas ✅) — El Lenguaje y Plataforma **AI-Native**

> **Un lenguaje pensado para millones de agentes LLM, compilado a código máquina nativo (`-O3` SIMD) y auditable de un vistazo por el ser humano.**
> **Cero magia. Cero Garbage Collector. Cero lifetimes. Cero autoridad ambiental. Paquetes firmados Ed25519. Servidor MCP nativo integrado.**

Durante décadas, C, C++, Java, Python o PHP se diseñaron bajo el mismo paradigma: *un lenguaje pensado para humanos para ejecutarse en máquinas*, con **autoridad ambiental ilimitada** (cualquier función o paquete importado puede abrir ficheros, conexiones de red o mutar memoria compartida en secreto).

**Nokyma (`.nk`)** invierte ese paradigma desde la raíz: es un lenguaje, compilador nativo AOT y plataforma modular en Rust (**Cargo Workspace de 11 crates**) pensado para que **agentes LLM generen, compilen e intercambien software empresarial de alto rendimiento sin alucinaciones, sin fugas de recursos y blindados criptográficamente frente a agentes intrusos**, manteniendo un código vertical que cualquier ingeniero humano lee como un libro de arriba abajo.

---

## 🛡️ ¿Qué hace único a Nokyma en Producción y Enjambres Multi-Agente?

| Reto Real en Producción | Lenguajes Tradicionales (C++/Java/Python/JS) | **Nokyma (`nokymac` Fases 1–4 ✅)** |
| :--- | :--- | :--- |
| **Velocidad CPU / Álgebra SIMD** | Python es 50x–600x más lento; C++ sacrifica seguridad de memoria | **`nokymac build --native` (`-O3` SIMD + Perceus Zero-Copy)**: **paridad con Rust (`98.8 ms` vs `98.9 ms`), `1.8x` más rápido que Go y `52x`–`641x` más rápido que Python 3.12** ([ver benchmarks](docs/human_ready/benchmarks.md)) |
| **Ataques *Supply-Chain* entre Agentes** | Un `npm`/`pip` paquete malicioso roba secretos en tiempo de importación | **Paquetes firmados `Ed25519` (RFC 8032) anclados al hash canónico AST + `nokyma.policy.json`** (`allow_caps = ["PURE_COMPUTATION"]` bloquea intrusos antes de compilar) |
| **Autoridad Ambiental** | Cualquier librería lee `/etc` o abre sockets sin declararlo | **Object-Capability Security (`FsCap`, `NetCap`, `EnvCap`, `ConfigCap`, `PgCap`, `MongoCap`, `QueueCap`, `SftpCap`, `EmailCap`)** desacoplados en [`crates/nokyma-*`](crates/README.md) |
| **Rendimiento JSON / SQL y Ergonomía HTTP** | Re-parseos ocultos o cadenas JSON escapadas a mano | **`JsonDoc` de pasada única (`O(log K)` / `O(1)`)** + **`pg_query_doc` sobre pool de conexiones PostgreSQL** + **`reply \|> http_json(status, Struct)`** con schemas OpenAPI 3.1 automáticos |
| **Pipelines CI/CD Multi-Stage Empresariales** | YAML frágil propenso a errores de indentación en LLMs | **`ConfigCap` jerárquico estricto (`default.json` + `<stage>.json` + `NOKYMA_CFG__*`)** auditado en CI con `nokymac check-config` |
| **Fugas de transacciones / sockets / colas** | `try/catch/finally` olvidados dejan locks colgados o pierden mensajes | **Perceus RAII determinista**: un `return` temprano dispara `PERCEUS_DROP`, ejecutando **`ROLLBACK` en `PgTx`/`KvTx`**, **HTTP 500 en `HttpReply`** y **reencolado/DLQ en `QueueMsg`** |
| **Protocolo con Agentes LLM y Entrenamiento** | Leer miles de líneas (riesgo de *prompt-injection*) y docs sin ejemplos | **`nokymac mcp` + `nokymac inspect`** (0 comentarios por defecto), **doctests `///` compilados** y corpus autogenerado **`llms-full.txt` + `llm_training_examples.jsonl`** |

---

## 🗺️ Estado Estratégico Ejecutado ([`ROADMAP.md`](ROADMAP.md))

```mermaid
flowchart LR
    F1["Fase 1 ✅<br/>Core nokymac v1.0<br/>(Perceus, Linealidad,<br/>ADTs, Bytecode VM)"] --> F2["Fase 2 ✅<br/>Runtime AI-Native, CQRS & MCP<br/>(Interfaces, PG Outbox + Mongo,<br/>HTTP/Queue/SFTP/Email, MCP)"]
    F2 --> F3["Fase 3 ✅<br/>Ergonomía, Config CI/CD & JSONL<br/>(http_json + OpenAPI, ConfigCap,<br/>JsonDoc O(1), Corpus LLM)"]
    F3 --> F4["Fase 4 ✅<br/>Workspace, Nativo AOT & Ed25519<br/>(10 Crates nokyma-*, build --native,<br/>Benchmarks, nokyma.policy.json)"]
```

Consulta la trazabilidad completa vinculada a Issues y Milestones cerrados de GitHub en [**`ROADMAP.md`**](ROADMAP.md) y el desglose de crates autónomos en [**`crates/README.md`**](crates/README.md).

---

## 📚 Documentación Dual, Benchmarks, Portal de API y Corpus LLM

### 📖 Referencia de API, OpenAPI 3.1 y Corpus LLM ([`docs/api/`](docs/api/)) — *Autogenerado por `nokymac doc` + GitHub Pages*
- [**Portal Interactivo HTML (`docs/api/index.html`)**](docs/api/index.html) — Buscador instantáneo de las **141 primitivas nativas** (con parámetros nombrados y ejemplos compilados), contratos `.nk` y rutas REST (`https://matienzar.github.io/nokymac/`).
- [**Especificación OpenAPI 3.1 (`docs/api/openapi.json`)**](docs/api/openapi.json) — Con `components.schemas` reales extraídos estáticamente de los `struct` usados en `http_json`.
- [**Corpus RAG / Fine-Tuning para LLMs (`llms.txt`, `llms-full.txt`, `llm_training_examples.jsonl`)**](docs/api/llms.txt) — Especificación consolidada y dataset JSONL 100% verificado por el compilador.
- [**Referencia Completa Stdlib (`docs/api/stdlib_reference.md`)**](docs/api/stdlib_reference.md) y [**Manifiestos de Módulos (`docs/api/modules_reference.md`)**](docs/api/modules_reference.md).

### 👤 Para Humanos ([`docs/human_ready/`](docs/human_ready/))
- [**Filosofía AI-First**](docs/human_ready/philosophy.md) · [**Tutorial Rápido**](docs/human_ready/tutorial.md) · [**Manual de Referencia del Lenguaje (LRM)**](docs/human_ready/language_reference.md) · [**Arquitectura del Workspace y AOT**](docs/human_ready/architecture.md) · [**Benchmarks vs C/Rust/Go/Python**](docs/human_ready/benchmarks.md) · [**Plan Estratégico y Contribución**](docs/human_ready/roadmap_and_contributing.md).

### 🤖 Para Agentes de IA y LLMs ([`docs/ai_ready/`](docs/ai_ready/))
- [**Índice AI-Ready (`docs/ai_ready/README.md`)**](docs/ai_ready/README.md) · [**System Prompt y 141 Primitivas**](docs/ai_ready/system_prompt.md) · [**Gramática EBNF**](docs/ai_ready/grammar.ebnf) · [**Reglas de Memoria Perceus**](docs/ai_ready/memory_rules.md) · [**Contrato CLI, `build`, `pkg` y MCP**](docs/ai_ready/diagnostics_and_cli.md).

---

## 🚀 Uso Rápido: AOT Nativo, Paquetes Firmados, Docker CQRS y MCP

**Único requisito:** Rust (`cargo`) y compilador C estándar (`gcc`/`cc` para `--native`) — **0 dependencias externas en los 10 crates de [`crates/`](crates/README.md)** y solo `logos` + `serde` en el compilador raíz.

```bash
# 1. Ejecutar las 22 suites modulares de integración + doctests en todo el Cargo Workspace
REQUIRE_DB_TESTS=1 cargo test --workspace

# 2. Compilar a binario nativo ELF (-O3 SIMD) y ejecutar benchmarks frente a C, Rust, Go y Python
cargo run --release -- build --native -o /tmp/fib_aot demo/aot_benchmarks/fib_collatz.nk && /tmp/fib_aot
bash benches/run_benchmarks.sh

# 3. Verificar paquetes firmados Ed25519 y ejecutar app protegida por nokyma.policy.json
cargo run -- pkg verify demo/signed_packages/vendor/pure_pricing/lib.nk --allow-caps PURE_COMPUTATION
cargo run -- run demo/signed_packages/app/main.nk

# 4. Levantar stack empresarial Docker (PostgreSQL 16 + Outbox + MongoDB 7 CQRS, NOKYMA_STAGE=prod)
cargo run -- check-config demo/pet_shop/config prod
docker compose up -d --build

# 5. Regenerar Portal API Docs + Corpus JSONL e iniciar Servidor MCP JSON-RPC 2.0
cargo run -- doc --out docs/api demo
cargo run -- mcp
```