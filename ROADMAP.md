# 🗺️ Nokyma (`nokymac`) — Master Engineering Roadmap

> **Fuente única de verdad estratégica y técnica del proyecto**, sincronizada con los [**Milestones**](https://github.com/matienzar/nokymac/milestones) e [**Issues**](https://github.com/matienzar/nokymac/issues) oficiales en GitHub para trazabilidad permanente entre humanos y agentes IA.

---

## Visión Global Ejecutada (Fases 1 a 4 Completadas ✅)

```mermaid
flowchart TD
    P1["Fase 1 ✅ COMPLETADA<br/>Compilador Core nokymac v1.0<br/>(Perceus, Linealidad, Contratos,<br/>ADTs/match, Share-Nothing, Bytecode VM)"] --> P2["Fase 2 ✅ COMPLETADA<br/>Runtime AI-Native, Protocolos, CQRS & MCP<br/>(interface/impl Liskov, Caps, HMAC-SHA256,<br/>Matrix f64, PG v3 + Outbox + Mongo CQRS, Docker, MCP)"]
    P2 --> P3["Fase 3 ✅ COMPLETADA (Milestone #1)<br/>Ergonomía, Config CI/CD, JsonDoc O(1) & Corpus LLM<br/>(#1 http_json + OpenAPI Schemas, #2 ConfigCap Stages,<br/>#3 Doc-Comments /// compilables, #4 Catálogo + Rustdoc + JSONL,<br/>#8 Motor JsonDoc de Pasada Única + pg_query_doc)"]
    P3 --> P4["Fase 4 ✅ COMPLETADA (Milestone #2)<br/>Cargo Workspace Multi-Crate, Nativo AOT/SIMD & Paquetes Firmados<br/>(#5 10 Crates nokyma-* + Pools PG/Mongo + TensorNd,<br/>#6 Backend Nativo AOT -O3 SIMD + Benchmarks C/Rust/Go/Python,<br/>#7 Firmas Ed25519 + Hash AST + nokyma.policy.json)"]
```

---

## Hitos Completados (Fases 1, 2, 3 y 4 ✅ — 22 Suites de Integración)

| Fase / Hito | Entregables Verificados | Suite de Tests |
| :--- | :--- | :--- |
| **Fase 1 (`v1.0`)** | Lexer/Parser LL(1), `while`/`break`/`continue`, `mut`, `List[T]`, ADTs + `match` exhaustivo, tipos refinados `where`, linealidad `unique`/`borrow`, Perceus (`Dup`/`Drop`/`Move`), concurrencia `task`/`Channel[T]`/`spawn`/`sync`, `import` multi-archivo, diagnósticos `--json` y `BytecodeVm`. | `tests/integration.rs`, `tests/hito4_*.rs` .. `tests/hito8_*.rs` |
| **Fase 2 (`2.1`–`2.10`)** | `interface`/`impl` Liskov, capacidades Zero-Trust (`FsCap`, `NetCap`, `EnvCap`), `SHA-256`/`HMAC-SHA256`, `Matrix` 2D, PostgreSQL v3.0 (`unique PgTx`) + Transactional Outbox + MongoDB 7 CQRS ([`demo/pet_shop/`](demo/pet_shop/README.md)), HTTP/Queue/SFTP/Email, Docker, `nokymac doc` y servidor MCP. | [`tests/p2_01_interfaces_and_stdlib.rs`](tests/p2_01_interfaces_and_stdlib.rs) .. [`tests/p2_08_apidocs_generator.rs`](tests/p2_08_apidocs_generator.rs) |
| **Hito 3.1 (#1)** | `http_json(unique HttpReply, Int, Struct \| List[Struct]) -> Unit` sin escapes, `let _ = expr` y `components.schemas` en OpenAPI 3.1. | [`tests/p3_01_ergonomics_and_openapi_schemas.rs`](tests/p3_01_ergonomics_and_openapi_schemas.rs) |
| **Hito 3.2 (#2)** | Configuración empresarial Multi-Stage CI/CD (`ConfigCap`: `default.json` + `<stage>.json` + overrides `NOKYMA_CFG__*`) y `nokymac check-config`. | [`tests/p3_02_multistage_config.rs`](tests/p3_02_multistage_config.rs) |
| **Hito 3.3 (#3)** | Doc-comments nativos `///` en `.nk`, doctests compilados y modo seguro anti-*prompt-injection* en `inspect` (`--with-docs`). | [`tests/p3_03_nk_doc_comments_and_doctests.rs`](tests/p3_03_nk_doc_comments_and_doctests.rs) |
| **Hito 3.4 (#4)** | Catálogo completo de primitivas stdlib, Rustdoc en `src/` (`cargo test --doc`) y corpus `llms.txt` + `llms-full.txt` + `llm_training_examples.jsonl`. | [`tests/p3_04_stdlib_catalog_rustdoc_and_jsonl.rs`](tests/p3_04_stdlib_catalog_rustdoc_and_jsonl.rs) |
| **Hito 3.5 (#8)** | Motor JSON de pasada única `JsonDoc` (`jdoc_*`) y consultas SQL directas `pg_query_doc` / `pg_tx_query_doc` con cero re-parseo. | [`tests/p3_05_zero_reparse_jsondoc.rs`](tests/p3_05_zero_reparse_jsondoc.rs) |
| **Hito 4.1 (#5)** | Desacoplamiento a **Cargo Workspace de 10 crates autónomos** ([`crates/README.md`](crates/README.md): `nokyma-json`, `nokyma-sec`, `nokyma-tensor` con `TensorNd` N-D, `nokyma-postgres` y `nokyma-mongodb` con pools de conexiones y consultas asíncronas, `nokyma-http`, `nokyma-queue`, `nokyma-sftp`, `nokyma-email`, `nokyma-kv`). | [`tests/p4_01_workspace_crates.rs`](tests/p4_01_workspace_crates.rs) |
| **Hito 4.2 (#6)** | Backend **Nativo Ahead-of-Time (`nokymac build --native` / `--emit-c`)** con especialización escalar sin boxing, reutilización *in-place* Perceus, kernels `Matrix` SIMD por bloques y [benchmarks reales frente a C, Rust, Go y Python](docs/human_ready/benchmarks.md) (`52.9x`–`641.5x` vs Python, paridad con Rust). | [`tests/p4_02_native_aot_and_simd.rs`](tests/p4_02_native_aot_and_simd.rs) |
| **Hito 4.3 (#7)** | **Registro Criptográfico Multi-Agente (`nokymac pkg`)**: implementación pura **Ed25519 (RFC 8032)** + hash canónico AST (`ast_sha256`) + manifiestos `nokyma.pkg.json` y políticas Zero-Trust `nokyma.policy.json` (`allow_caps = ["PURE_COMPUTATION"]` o subconjunto explícito) verificadas automáticamente en `import`. | [`tests/p4_03_signed_packages_and_caps_policy.rs`](tests/p4_03_signed_packages_and_caps_policy.rs) |

---

## Próximo Paso Evolutivo (Fase 5 — Ecosistema Público Distribuido)

Con los 10 crates oficiales ya aislados bajo [`crates/`](crates/README.md) con **0 dependencias externas**, el compilador AOT nativo operativo y la auditoría criptográfica `Ed25519` integrada en el cargador de módulos, el siguiente horizonte natural cuando se decida abrir la organización pública es:
1. Publicación automatizada de cada crate de `crates/nokyma-*` en repositorios dedicados / `crates.io`.
2. Servicio HTTP público de registro de paquetes Nokyma indexado por `pubkey` Ed25519 y `ast_sha256`.
3. Backend GPU dedicado (`SPIR-V` / `WebGPU` compute shaders) conectado al trait `ComputeBackend` de `nokyma-tensor`.
