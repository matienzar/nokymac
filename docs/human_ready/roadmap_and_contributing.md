# Plan Estratégico y Guía de Contribución (`nokymac`)

Este documento refleja el estado real alcanzado tras completar las **Fases 1 y 2**, cómo están estructurados los módulos para su futura extracción a repositorios dedicados (Fase 3) y cómo colaborar en el proyecto.

---

## 1. Hitos Completados (Fases 1 y 2 ✅ — 85 Tests en 12 Suites)

| Bloque | Estado | Cobertura en el Repositorio |
| :--- | :---: | :--- |
| **Fase 1 (`v1.0`):** Core, `while`/`mut`, `List`/ADTs/`match`, Perceus, Share-Nothing, `import`, Bytecode VM | ✅ | `tests/integration.rs`, `tests/hito4_*.rs` .. `tests/hito8_*.rs` |
| **Hito 2.1:** Interfaces (`interface`/`impl`), `Self`, herencia Liskov de contratos y `src/stdlib/` modular | ✅ | [`tests/p2_01_interfaces_and_stdlib.rs`](../../tests/p2_01_interfaces_and_stdlib.rs) |
| **Hito 2.2:** Capacidades `FsCap`/`NetCap`, `SHA-256`/`HMAC-SHA256`, sobres anti-intruso y cuotas `VmLimits` | ✅ | [`tests/p2_02_security_caps_and_fuel.rs`](../../tests/p2_02_security_caps_and_fuel.rs) |
| **Hito 2.3:** Motor Matricial 2D `Matrix` (`f64` contiguo) + reutilización *in-place* cero-copia Perceus | ✅ | [`tests/p2_03_tensors_and_perceus.rs`](../../tests/p2_03_tensors_and_perceus.rs) |
| **Hito 2.4:** Ficheros atómicos sandboxed, JSON canónico y transacciones `KvTx` con `ROLLBACK` en `Drop` | ✅ | [`tests/p2_04_fs_json_and_tx.rs`](../../tests/p2_04_fs_json_and_tx.rs) |
| **Hito 2.5:** HTTP/1.1 real sobre TCP, colas con auto-reencolado + DLQ, `SftpCap` y `EmailCap` | ✅ | [`tests/p2_05_protocols_http_queue_sftp_email.rs`](../../tests/p2_05_protocols_http_queue_sftp_email.rs) |
| **Hito 2.6:** Introspección AI-First (`nokymac inspect`) y Servidor MCP JSON-RPC 2.0 (`nokymac mcp`) | ✅ | [`tests/p2_06_mcp_server_and_introspection.rs`](../../tests/p2_06_mcp_server_and_introspection.rs) |

---

## 2. Fase 3 (Próxima Etapa): Extracción Multi-Repositorio, Nativo AOT y GPU

Cada submódulo bajo [`src/stdlib/`](../../src/stdlib/) ha sido diseñado sin acoplamiento circular para poder extraerse limpiamente en repositorios independientes de GitHub cuando toque desacoplar el monorepo:

1. **Extracción de Crates Oficiales:**
   - `nokyma-sec` (`caps.rs`, `crypto.rs`, `security.rs`)
   - `nokyma-tensor` (`tensor.rs` + aceleración SIMD / kernels GPU WebGPU/CUDA)
   - `nokyma-kv` (`kv_tx.rs` + motor WAL persistente en disco / conectores PostgreSQL/SQLite)
   - `nokyma-http` (`http.rs` + TLS / pool asíncrono)
   - `nokyma-queue`, `nokyma-sftp`, `nokyma-email` (`queue.rs`, `protocols.rs` con transporte SSH2/SMTP TLS real)
2. **Backend Nativo Ahead-of-Time (`v2.0`):**
   - Compilación directa de `Nokyma IR` (con primitivas `Dup`/`Drop`/`Move` ya resueltas) a código máquina vía Cranelift/LLVM.
3. **Registro Firmado de Paquetes Multi-Agente:**
   - Distribución de módulos `.nk` firmados criptográficamente cuyo manifiesto `nokymac inspect --json` declara de antemano las capacidades exactas que necesitan.

---

## 3. Reglas de Ingeniería para Colaboradores (Humanos e IAs)

1. **Cero Autoridad Ambiental:** Ninguna primitiva nueva puede tocar disco, red, reloj o procesos sin recibir un token de capacidad explícito en su firma.
2. **Modularidad y Tests por Dominio:** Mantener los archivos pequeños y añadir tests en suites separadas bajo [`tests/`](../../tests/README.md) usando [`tests/common/mod.rs`](../../tests/common/mod.rs) para verificar siempre la paridad entre `BytecodeVm` y `VirtualMachine` (`--ir`).
3. **Sincronización Documental Dual:** Todo cambio sintáctico, de stdlib o de protocolo MCP debe reflejarse en `docs/human_ready/` y `docs/ai_ready/` manteniendo `cargo test` al 100% en verde y 0 warnings.
