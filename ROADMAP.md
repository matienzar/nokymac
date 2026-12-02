# 🗺️ Nokyma (`nokymac`) — Master Engineering Roadmap

> **Fuente única de verdad estratégica y técnica del proyecto**, sincronizada con los [**Milestones**](https://github.com/matienzar/nokymac/milestones) e [**Issues**](https://github.com/matienzar/nokymac/issues) oficiales en GitHub para trazabilidad permanente entre humanos y agentes IA.

---

## Visión a Medio y Largo Plazo

```mermaid
flowchart TD
    P1["Fase 1 ✅ COMPLETADA<br/>Compilador Core nokymac v1.0<br/>(Perceus, Linealidad, Contratos,<br/>ADTs/match, Share-Nothing, Bytecode VM)"] --> P2["Fase 2 ✅ COMPLETADA<br/>Runtime AI-Native, Protocolos, CQRS & MCP<br/>(interface/impl Liskov, Caps, HMAC-SHA256,<br/>Matrix f64, PG v3 + Outbox + Mongo CQRS, Docker, MCP)"]
    P2 --> P3["Fase 3 🚀 EN EJECUCIÓN (Milestone #1)<br/>Ergonomía, Config CI/CD & Corpus de Entrenamiento LLM<br/>(#1 http_json + OpenAPI Schemas, #2 ConfigCap Stages,<br/>#3 Doc-Comments /// compilables, #4 Catálogo + Rustdoc + JSONL)"]
    P3 --> P4["Fase 4 🔭 HORIZONTE (Milestone #2)<br/>Ecosistema Multi-Repositorio, AOT/GPU & Paquetes Firmados<br/>(#5 Crates dedicados, #6 Cranelift/LLVM + GPU,<br/>#7 Registro criptográfico Zero-Trust)"]
```

---

## Hitos Completados (Fases 1 y 2 ✅)

| Fase / Hito | Entregables Verificados | Suite de Tests |
| :--- | :--- | :--- |
| **Fase 1 (`v1.0`)** | Lexer/Parser LL(1), `while`/`break`/`continue`, `mut`, `List[T]`, ADTs + `match` exhaustivo, tipos refinados `where`, linealidad `unique`/`borrow`, Perceus (`Dup`/`Drop`/`Move`), concurrencia `task`/`Channel[T]`/`spawn`/`sync`, `import` multi-archivo, diagnósticos `--json` y `BytecodeVm`. | `tests/integration.rs`, `tests/hito4_*.rs` .. `tests/hito8_*.rs` |
| **Hito 2.1** | `interface` / `impl` de primera clase con `Self`, despacho estático y herencia obligatoria Liskov de contratos `requires`/`ensures`. | [`tests/p2_01_interfaces_and_stdlib.rs`](tests/p2_01_interfaces_and_stdlib.rs) |
| **Hito 2.2** | Seguridad Zero-Trust (`FsCap`, `NetCap`, `EnvCap`), criptografía pura `SHA-256` + `HMAC-SHA256`, sobres `seal_envelope`/`verify_envelope` y cuotas `VmLimits` (`--max-steps`, `--max-alloc`). | [`tests/p2_02_security_caps_and_fuel.rs`](tests/p2_02_security_caps_and_fuel.rs) |
| **Hito 2.3** | Motor matricial 2D `Matrix` (`f64` contiguo) con reutilización *in-place* cero-copia Perceus. | [`tests/p2_03_tensors_and_perceus.rs`](tests/p2_03_tensors_and_perceus.rs) |
| **Hito 2.4** | Ficheros atómicos sandboxed, JSON RFC 8259 canónico y transacciones `KvTx` con `ROLLBACK` en `Drop`. | [`tests/p2_04_fs_json_and_tx.rs`](tests/p2_04_fs_json_and_tx.rs) |
| **Hito 2.5** | HTTP/1.1 real sobre TCP (`unique HttpReply` auto-500 en `Drop`), colas con reencolado + DLQ (`QueueCap`), `SftpCap` y `EmailCap`. | [`tests/p2_05_protocols_http_queue_sftp_email.rs`](tests/p2_05_protocols_http_queue_sftp_email.rs) |
| **Hito 2.6** | Introspección AI-First (`nokymac inspect`) inmune a *prompt-injection* y servidor MCP JSON-RPC 2.0 (`nokymac mcp`). | [`tests/p2_06_mcp_server_and_introspection.rs`](tests/p2_06_mcp_server_and_introspection.rs) |
| **Hitos 2.7–2.10** | Drivers nativos PostgreSQL v3.0 (`SCRAM-SHA-256`, `unique PgTx` con `ROLLBACK` en `Drop`) + MongoDB 7 (`OP_MSG`/`BSON`), CRUD [`demo/pet_shop/`](demo/pet_shop/README.md) con Transactional Outbox, `Dockerfile` + `docker-compose.yml` y portal GitHub Pages vía `nokymac doc`. | [`tests/p2_07_postgres_mongo_outbox_cqrs.rs`](tests/p2_07_postgres_mongo_outbox_cqrs.rs), [`tests/p2_08_apidocs_generator.rs`](tests/p2_08_apidocs_generator.rs) |

---

## Fase 3 — Ergonomía AI+Human, Configuración Multi-Stage CI/CD & Corpus LLM ([Milestone #1](https://github.com/matienzar/nokymac/milestone/1))

### 1. [Issue #1 — Ergonomía HTTP/JSON sin escapes (`http_json`), `let _ =` y OpenAPI 3.1 `components.schemas`](https://github.com/matienzar/nokymac/issues/1)
- **Problema resuelto:** elimina cadenas JSON escapadas a mano (`"{\"error\":...}"`) y variables muertas (`let ok = ...`).
- **Diseño acordado:**
  - Forzar `struct` explícito (o `List[Struct]`) con `reply |> http_json(status, valor) -> Unit` para que tanto el compilador como OpenAPI 3.1 conozcan el esquema exacto al 100%.
  - Soportar `let _ = expr` prohibiendo descartar recursos lineales `unique`.
  - Emitir `components.schemas` completos en `docs/api/openapi.json`.

### 2. [Issue #2 — Configuración Empresarial Multi-Stage CI/CD (`ConfigCap`)](https://github.com/matienzar/nokymac/issues/2)
- **Problema resuelto:** parametrización limpia por stage (`dev`, `staging`, `prod`) en pipelines empresariales sin mezclar secretos en ficheros ni sufrir ambigüedades de indentación YAML en LLMs.
- **Diseño acordado:**
  - Formato **JSON estricto jerárquico**: `config/default.json` + `config/<stage>.json` + *overrides* autorizados por `EnvCap` (`NOKYMA_CFG__...`).
  - Subcomando `nokymac check-config <dir> <stage>` ejecutable en GitHub Actions / GitLab CI antes de desplegar.

### 3. [Issue #3 — Doc-Comments nativos `///` en `.nk` y Doctests Compilados](https://github.com/matienzar/nokymac/issues/3)
- **Problema resuelto:** capturar intención semántica y ejemplos de uso en `.nk` garantizando que ningún ejemplo quede obsoleto y preservando el modo seguro sin texto libre por defecto en `nokymac inspect` (`--with-docs` opcional).
- **Diseño acordado:**
  - Tokenización y parseo de bloques `///` adjuntos a declaraciones e interfaces.
  - Compilación y chequeo estático automático de bloques ```` ```nokyma ```` durante `nokymac doc`.

### 4. [Issue #4 — Catálogo Rico de Stdlib, Rustdoc Completo del Compilador y Dataset SFT/RAG para LLMs](https://github.com/matienzar/nokymac/issues/4)
- **Problema resuelto:** dotar a toda la API Doc y al código interno del compilador de explicaciones detalladas, nombres de parámetros y ejemplos verificables listos para humanos y entrenamiento de LLMs.
- **Diseño acordado:**
  - `src/stdlib/docs_catalog.rs` con parámetros nombrados, semántica Perceus/errores y ejemplo `.nk` verificado para cada una de las >110 primitivas.
  - Documentación Rustdoc (`//!` y `///`) + doctests en `src/` verificados por `cargo test --doc`.
  - Generación automática de `docs/api/llms.txt`, `docs/api/llms-full.txt` y `docs/api/llm_training_examples.jsonl`.

---

## Fase 4 — Separación Multi-Repositorio, Nativo AOT/GPU & Registro Firmado ([Milestone #2](https://github.com/matienzar/nokymac/milestone/2))

- **[Issue #5 — Extracción Multi-Repositorio de Crates Oficiales](https://github.com/matienzar/nokymac/issues/5):** `nokyma-sec`, `nokyma-postgres`, `nokyma-mongodb`, `nokyma-http`, `nokyma-queue`, `nokyma-sftp`, `nokyma-email`, `nokyma-tensor`.
- **[Issue #6 — Backend Nativo Ahead-of-Time (Cranelift/LLVM) y Kernels SIMD/GPU](https://github.com/matienzar/nokymac/issues/6):** compilación directa desde `Nokyma IR` + Perceus sin GC.
- **[Issue #7 — Registro Criptográfico de Paquetes Multi-Agente](https://github.com/matienzar/nokymac/issues/7):** distribución Zero-Trust anclada a hashes AST y políticas declarativas de capacidades.
