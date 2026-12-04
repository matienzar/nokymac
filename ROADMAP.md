# 🗺️ Nokyma (`nokymac`) — Master Engineering Roadmap

> **Fuente única de verdad estratégica y técnica del proyecto**, sincronizada con los [**Milestones**](https://github.com/matienzar/nokymac/milestones) e [**Issues**](https://github.com/matienzar/nokymac/issues) oficiales en GitHub para trazabilidad permanente entre humanos y agentes IA.

---

## Visión a Medio y Largo Plazo

```mermaid
flowchart TD
    P1["Fase 1 ✅ COMPLETADA<br/>Compilador Core nokymac v1.0<br/>(Perceus, Linealidad, Contratos,<br/>ADTs/match, Share-Nothing, Bytecode VM)"] --> P2["Fase 2 ✅ COMPLETADA<br/>Runtime AI-Native, Protocolos, CQRS & MCP<br/>(interface/impl Liskov, Caps, HMAC-SHA256,<br/>Matrix f64, PG v3 + Outbox + Mongo CQRS, Docker, MCP)"]
    P2 --> P3["Fase 3 ✅ COMPLETADA (Milestone #1)<br/>Ergonomía, Config CI/CD, JsonDoc O(1) & Corpus LLM<br/>(#1 http_json + OpenAPI Schemas, #2 ConfigCap Stages,<br/>#3 Doc-Comments /// compilables, #4 Catálogo + Rustdoc + JSONL,<br/>#8 Motor JsonDoc de Pasada Única + pg_query_doc)"]
    P3 --> P4["Fase 4 🔭 PRÓXIMO HORIZONTE (Milestone #2)<br/>Ecosistema Multi-Repositorio, AOT/GPU & Paquetes Firmados<br/>(#5 Crates dedicados, #6 Cranelift/LLVM + GPU,<br/>#7 Registro criptográfico Zero-Trust)"]
```

---

## Hitos Completados (Fases 1, 2 y 3 ✅)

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
| **Hito 3.1 (#1)** | `http_json(unique HttpReply, Int, Struct \| List[Struct]) -> Unit` sin escapes manuales, descarte seguro `let _ = expr` (bloqueando fugas `unique`) y extracción completa de `components.schemas` en OpenAPI 3.1. | [`tests/p3_01_ergonomics_and_openapi_schemas.rs`](tests/p3_01_ergonomics_and_openapi_schemas.rs) |
| **Hito 3.2 (#2)** | Configuración empresarial Multi-Stage CI/CD (`ConfigCap`: `default.json` + `<stage>.json` + overrides `NOKYMA_CFG__*` vía `EnvCap`) y validador `nokymac check-config <dir> <stage>`. | [`tests/p3_02_multistage_config.rs`](tests/p3_02_multistage_config.rs) |
| **Hito 3.3 (#3)** | Doc-comments nativos `///` en `.nk`, verificación compilada automática de bloques ```` ```nokyma ```` y modo seguro anti-*prompt-injection* en `inspect` (`--with-docs` opt-in). | [`tests/p3_03_nk_doc_comments_and_doctests.rs`](tests/p3_03_nk_doc_comments_and_doctests.rs) |
| **Hito 3.4 (#4)** | Catálogo rico de las 138 primitivas stdlib (parámetros nombrados + ejemplos compilados), Rustdoc completo en `src/` (`cargo test --doc`) y corpus `llms.txt` + `llms-full.txt` + `llm_training_examples.jsonl`. | [`tests/p3_04_stdlib_catalog_rustdoc_and_jsonl.rs`](tests/p3_04_stdlib_catalog_rustdoc_and_jsonl.rs) |
| **Hito 3.5 (#8)** | Motor JSON de pasada única `JsonDoc` (`Arc<JsonVal>`) con `json_parse` -> `JsonParseResult`, accesores `O(log K)` / `O(1)` (`jdoc_has_all`, `jdoc_str`/`_or`, `jdoc_get`, `jdoc_at`) y consultas SQL directas `pg_query_doc` / `pg_tx_query_doc` con cero re-parseo. | [`tests/p3_05_zero_reparse_jsondoc.rs`](tests/p3_05_zero_reparse_jsondoc.rs) |

---

## Detalle de Diseño — Fase 3 Completada ✅ ([Milestone #1](https://github.com/matienzar/nokymac/milestone/1))

1. **[Issue #1 — Ergonomía HTTP/JSON sin escapes (`http_json`), `let _ =` y OpenAPI 3.1 `components.schemas`](https://github.com/matienzar/nokymac/issues/1)** ✅
   - `reply |> http_json(status, valor) -> Unit` exige `struct` o `List[Struct]` para que el compilador y OpenAPI 3.1 conozcan el esquema exacto al 100%, mientras `let _ = expr` elimina variables muertas prohibiendo descartar recursos `unique`.
2. **[Issue #2 — Configuración Empresarial Multi-Stage CI/CD (`ConfigCap`)](https://github.com/matienzar/nokymac/issues/2)** ✅
   - Fusión jerárquica determinista `config/default.json` + `config/<stage>.json` + overrides `EnvCap` (`NOKYMA_CFG__*`) validada en CI con `nokymac check-config`.
3. **[Issue #3 — Doc-Comments nativos `///` en `.nk` y Doctests Compilados](https://github.com/matienzar/nokymac/issues/3)** ✅
   - Bloques `///` adjuntos al AST y compilación estática de todos los fragmentos ```` ```nokyma ```` en `nokymac doc`, preservando `inspect` libre de comentarios por defecto.
4. **[Issue #4 — Catálogo Rico de Stdlib, Rustdoc Completo del Compilador y Dataset SFT/RAG para LLMs](https://github.com/matienzar/nokymac/issues/4)** ✅
   - 138 primitivas documentadas y verificadas en `src/stdlib/docs_catalog.rs`, 7 doctests Rust ejecutables en `src/` y exportación automática a `llms-full.txt` y `llm_training_examples.jsonl`.
5. **[Issue #8 — Motor JSON de Pasada Única `O(1)` (`JsonDoc` / `jdoc_*`) y Consultas SQL Directas (`pg_query_doc`)](https://github.com/matienzar/nokymac/issues/8)** ✅
   - Elimina el re-parseo lineal/cuadrático sobre `String`: `json_parse(raw)` construye un árbol inmutable `JsonDoc` una sola vez en la frontera HTTP y `pg_query_doc` / `pg_tx_query_doc` entregan filas PostgreSQL decodificadas directamente en memoria.

---

## Fase 4 — Separación Multi-Repositorio, Nativo AOT/GPU & Registro Firmado ([Milestone #2](https://github.com/matienzar/nokymac/milestone/2))

- **[Issue #5 — Extracción Multi-Repositorio de Crates Oficiales](https://github.com/matienzar/nokymac/issues/5):** `nokyma-sec`, `nokyma-postgres`, `nokyma-mongodb`, `nokyma-http`, `nokyma-queue`, `nokyma-sftp`, `nokyma-email`, `nokyma-tensor`.
- **[Issue #6 — Backend Nativo Ahead-of-Time (Cranelift/LLVM) y Kernels SIMD/GPU](https://github.com/matienzar/nokymac/issues/6):** compilación directa desde `Nokyma IR` + Perceus sin GC.
- **[Issue #7 — Registro Criptográfico de Paquetes Multi-Agente](https://github.com/matienzar/nokymac/issues/7):** distribución Zero-Trust anclada a hashes AST y políticas declarativas de capacidades.
