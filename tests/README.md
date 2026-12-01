# Arquitectura de Tests de `nokymac`

Para evitar ficheros monolíticos y mantener tiempos de compilación y diagnóstico mínimos, la batería de pruebas de integración está organizada modularmente por dominio y fase, apoyándose en el *harness* común [`tests/common/mod.rs`](common/mod.rs) (que exige **paridad 100% entre la `BytecodeVm` y la `VirtualMachine` IR** en cada test).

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
- `p2_07_postgres_mongo_outbox_cqrs.rs` — Drivers binarios nativos PostgreSQL v3.0 (`SCRAM-SHA-256`, `unique PgTx` con `ROLLBACK` automático en `Drop`) + MongoDB 7 (`OP_MSG`/`BSON`) + CRUD REST PetShop con Transactional Outbox E2E.
- `p2_08_apidocs_generator.rs` — Generador determinista `nokymac doc` (Portal HTML, especificación OpenAPI 3.1.0 y referencias Markdown).
