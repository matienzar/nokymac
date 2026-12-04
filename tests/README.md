# Arquitectura de Tests de `nokymac`

Para evitar ficheros monolíticos y mantener tiempos de compilación y diagnóstico mínimos, la batería de pruebas de integración está organizada modularmente por dominio y fase (**22 suites de integración + doctests Rust y `.nk`**), apoyándose en el *harness* común [`tests/common/mod.rs`](common/mod.rs) (que exige **paridad 100% entre la `BytecodeVm` y la `VirtualMachine` IR**).

## Mapa de Suites

### Infraestructura Común
- `common/mod.rs` — Compilación, ejecución dual (Bytecode + IR), verificación de `MemoryStats` y creación de entornos temporales aislados.

### Fase 1 — Core del Compilador (`nokymac v1.0`)
- `integration.rs` — Flujo base, `while`, inmutabilidad `mut`, `struct` y Perceus inicial.
- `hito4_core_and_contracts.rs` — `%`, `Float`/`String`, `break`/`continue`, `else if` y contratos estáticos.
- `hito5_lists_adts_match.rs` — `List[T]`, Tipos Suma (ADTs) y `match` exhaustivo.
- `hito6_linearity_perceus_refinements.rs` — Linealidad estricta (`unique`/`borrow`), `Dup`/`Drop` y tipos refinados (`where`).
- `hito7_concurrency_channels.rs` — Concurrencia Share-Nothing (`task`, `Channel[T]`, `spawn`, `sync`).
- `hito8_modules_diagnostics_bytecode.rs` — Módulos `import`, stdlib base, `--json`, `disasm` y `BytecodeVm`.

### Fase 2 — Runtime AI-Native, Seguridad Multi-Agente, Matrices, Protocolos y MCP
- `p2_01_interfaces_and_stdlib.rs` — Interfaces (`interface`/`impl`), `Self`, herencia de contratos Liskov y despacho estático.
- `p2_02_security_caps_and_fuel.rs` — Capacidades sin autoridad ambiental, criptografía `HMAC-SHA256`, sobres anti-intrusión y cuotas `VmLimits`.
- `p2_03_tensors_and_perceus.rs` — Matrices 2D contiguas (`f64`) y reutilización *in-place* con Perceus.
- `p2_04_fs_json_and_tx.rs` — Ficheros sandboxed (`FsCap`), JSON canónico y transacciones `KvTx` con rollback automático en `Drop`.
- `p2_05_protocols_http_queue_sftp_email.rs` — HTTP/REST sobre TCP real, colas con `Ack`/`Nack` + DLQ, SFTP y Email.
- `p2_06_mcp_server_and_introspection.rs` — Introspección AI-First (`nokymac inspect`) y servidor MCP JSON-RPC 2.0 (`nokymac mcp`).
- `p2_07_postgres_mongo_outbox_cqrs.rs` — Drivers binarios PostgreSQL v3.0 (`SCRAM-SHA-256`, `unique PgTx` con `ROLLBACK` en `Drop`) + MongoDB 7 (`OP_MSG`/`BSON`) + CRUD REST PetShop E2E.
- `p2_08_apidocs_generator.rs` — Generador determinista `nokymac doc` (Portal HTML, especificación OpenAPI 3.1.0 y referencias Markdown).

### Fase 3 — Ergonomía Tipada, Config Multi-Stage CI/CD, Doctests, Corpus LLM y `JsonDoc` `O(1)`
- `p3_01_ergonomics_and_openapi_schemas.rs` — Descarte seguro `let _ = expr` (rechazando tipos `unique`), `http_json` sin escapes y `components.schemas` en OpenAPI 3.1.
- `p3_02_multistage_config.rs` — Fusión jerárquica `ConfigCap` (`default.json` + `<stage>.json` + `NOKYMA_CFG__*`) y `nokymac check-config`.
- `p3_03_nk_doc_comments_and_doctests.rs` — Doc-comments `///` en `.nk`, doctests compilados y aislamiento anti-*prompt-injection* en `inspect`.
- `p3_04_stdlib_catalog_rustdoc_and_jsonl.rs` — Cobertura 100% del catálogo de 141 primitivas stdlib y corpus `llms-full.txt` + `llm_training_examples.jsonl`.
- `p3_05_zero_reparse_jsondoc.rs` — Motor JSON de pasada única (`json_parse`, `JsonDoc`, `jdoc_has_all`, `jdoc_get`, `jdoc_at`) y consultas SQL `pg_query_doc` / `pg_tx_query_doc`.

### Fase 4 — Cargo Workspace Multi-Crate, Backend Nativo AOT/SIMD y Paquetes Firmados Ed25519
- `p4_01_workspace_crates.rs` — Consumo autónomo de los 10 crates `crates/nokyma-*`, tensores N-dimensionales `TensorNd`, `matmul` SIMD paralelo y pools de conexiones + consultas asíncronas en PostgreSQL/MongoDB.
- `p4_02_native_aot_and_simd.rs` — Compilación nativa `nokymac build --native` (`-O3` SIMD), especialización escalar sin boxing, reutilización *in-place* Perceus en binarios ELF y paridad triple (`IR VM == Bytecode VM == ELF Nativo`).
- `p4_03_signed_packages_and_caps_policy.rs` — Vectores oficiales RFC 8032 `Ed25519`, hash canónico AST inmune a comentarios y bloqueo de intrusos / escalada de capacidades mediante `nokyma.policy.json`.
