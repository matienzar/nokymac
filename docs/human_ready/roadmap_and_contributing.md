# Plan Estratégico y Guía de Contribución (`nokymac`)

Este documento resume el estado alcanzado tras completar las **Fases 1, 2 y 3** (ver trazabilidad detallada en [`ROADMAP.md`](../../ROADMAP.md) y en los [Milestones de GitHub](https://github.com/matienzar/nokymac/milestones)), cómo están estructurados los módulos para su extracción a repositorios dedicados (Fase 4) y cómo colaborar en el proyecto.

---

## 1. Hitos Completados (Fases 1, 2 y 3 ✅ — 19 Suites de Integración + Doctests Rust & `.nk`)

| Bloque | Estado | Cobertura en el Repositorio |
| :--- | :---: | :--- |
| **Fase 1 (`v1.0`):** Core, `while`/`mut`, `List`/ADTs/`match`, Perceus, Share-Nothing, `import`, Bytecode VM | ✅ | `tests/integration.rs`, `tests/hito4_*.rs` .. `tests/hito8_*.rs` |
| **Fase 2 (Hitos 2.1–2.10):** `interface`/`impl` Liskov, `FsCap`/`NetCap`/`EnvCap`, `HMAC-SHA256`, `Matrix` 2D, PostgreSQL v3.0 (`unique PgTx`) + Outbox + MongoDB 7 CQRS, HTTP/Queue/SFTP/Email, Docker, `nokymac doc` y MCP | ✅ | [`tests/p2_01_interfaces_and_stdlib.rs`](../../tests/p2_01_interfaces_and_stdlib.rs) .. [`tests/p2_08_apidocs_generator.rs`](../../tests/p2_08_apidocs_generator.rs) |
| **Hito 3.1 (#1):** `http_json` tipado sin escapes, descarte `let _ =` y OpenAPI 3.1 `components.schemas` | ✅ | [`tests/p3_01_ergonomics_and_openapi_schemas.rs`](../../tests/p3_01_ergonomics_and_openapi_schemas.rs) |
| **Hito 3.2 (#2):** Configuración empresarial Multi-Stage CI/CD (`ConfigCap` + `nokymac check-config`) | ✅ | [`tests/p3_02_multistage_config.rs`](../../tests/p3_02_multistage_config.rs) |
| **Hito 3.3 (#3):** Doc-comments `///` en `.nk`, doctests compilados y aislamiento seguro en `inspect` | ✅ | [`tests/p3_03_nk_doc_comments_and_doctests.rs`](../../tests/p3_03_nk_doc_comments_and_doctests.rs) |
| **Hito 3.4 (#4):** Catálogo de las 138 primitivas stdlib, Rustdoc completo en `src/` y corpus JSONL SFT/RAG | ✅ | [`tests/p3_04_stdlib_catalog_rustdoc_and_jsonl.rs`](../../tests/p3_04_stdlib_catalog_rustdoc_and_jsonl.rs) |
| **Hito 3.5 (#8):** Motor JSON de pasada única `JsonDoc` (`jdoc_*`) y consultas SQL `pg_query_doc` sin re-parseo | ✅ | [`tests/p3_05_zero_reparse_jsondoc.rs`](../../tests/p3_05_zero_reparse_jsondoc.rs) |

---

## 2. Fase 4 (Próxima Etapa — [Milestone #2](https://github.com/matienzar/nokymac/milestone/2)): Extracción Multi-Repo, Nativo AOT y GPU

Cada submódulo bajo [`src/stdlib/`](../../src/stdlib/) ha sido diseñado sin acoplamiento circular para extraerse limpiamente en repositorios independientes:

1. **[Issue #5 — Extracción de Crates Oficiales](https://github.com/matienzar/nokymac/issues/5):**
   - `nokyma-sec` (`caps.rs`, `crypto.rs`, `security.rs`), `nokyma-config` (`config.rs`), `nokyma-json` (`json.rs`, `json_doc.rs`)
   - `nokyma-tensor` (`tensor.rs` + aceleración SIMD / kernels GPU WebGPU/CUDA)
   - `nokyma-postgres` y `nokyma-mongodb` (`postgres/`, `mongodb/`)
   - `nokyma-http`, `nokyma-queue`, `nokyma-sftp`, `nokyma-email`
2. **[Issue #6 — Backend Nativo Ahead-of-Time (Cranelift/LLVM) y Kernels GPU](https://github.com/matienzar/nokymac/issues/6):**
   - Compilación directa de `Nokyma IR` (con primitivas `Dup`/`Drop`/`Move` ya resueltas) a código máquina sin GC.
3. **[Issue #7 — Registro Criptográfico de Paquetes Multi-Agente](https://github.com/matienzar/nokymac/issues/7):**
   - Distribución Zero-Trust de módulos `.nk` firmados cuyo manifiesto `nokymac inspect --json` declara de antemano las capacidades exactas requeridas.

---

## 3. Reglas de Ingeniería para Colaboradores (Humanos e IAs)

1. **Cero Autoridad Ambiental:** Ninguna primitiva nueva puede tocar disco, red, configuración, reloj o procesos sin recibir un token de capacidad explícito en su firma.
2. **Modularidad y Tests por Dominio:** Mantener los archivos pequeños y añadir tests en suites separadas bajo [`tests/`](../../tests/README.md) usando [`tests/common/mod.rs`](../../tests/common/mod.rs) para verificar siempre la paridad entre `BytecodeVm` y `VirtualMachine` (`--ir`).
3. **Catálogo Stdlib y Sincronización Documental Dual:** Toda primitiva nueva debe documentarse con ejemplo compilable en [`src/stdlib/docs_catalog.rs`](../../src/stdlib/docs_catalog.rs), reflejarse en `docs/human_ready/` + `docs/ai_ready/`, regenerar `cargo run -- doc --out docs/api demo` y mantener `cargo test` + `cargo doc --no-deps` con 0 warnings.
