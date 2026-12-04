# Arquitectura del Compilador, Cargo Workspace, Backend AOT y Registro Firmado (`nokymac` Fase 4)

`nokymac` está organizado como un **Cargo Workspace de 11 miembros** (compilador raíz + **10 crates autónomos bajo [`crates/`](../../crates/README.md) con cero dependencias externas**), manteniendo únicamente `logos` y `serde` en el compilador raíz.

---

## 1. Pipeline Completo Multi-Backend y Auditoría Zero-Trust

```mermaid
flowchart TD
    SRC["Archivos fuente .nk<br/>(import + nokyma.policy.json)"] --> PKG["0. Auditoría Criptográfica de Paquetes<br/>src/pkg/ (Ed25519 + Hash AST + allow_caps)"]
    PKG --> LOADER["1. Module Loader + Lexer /// + Parser LL(1)<br/>src/frontend/"]
    LOADER --> TC["2. Type Checker + Interfaces Liskov<br/>+ Linealidad + Share-Nothing<br/>src/semantic/typecheck/"]
    TC -- "inspect / MCP" --> MCP["Introspección AI-First & Servidor MCP<br/>src/mcp/"]
    TC -- "nokymac doc" --> DOCGEN["Doctests .nk + OpenAPI 3.1 + Corpus JSONL<br/>src/docgen/"]
    TC -- "Válido ✅" --> LOWER["3. Lowering Tipado + Herencia Contratos<br/>src/ir/lower/"]
    LOWER --> PERCEUS["4. Optimizador Perceus<br/>src/ir/perceus.rs<br/>(Dup / Drop RAII / Move In-Place)"]
    PERCEUS --> AOT["5a. Backend Nativo AOT (-O3 SIMD)<br/>src/codegen/ -> Binario ELF Nativo"]
    PERCEUS --> BCVM["5b. Bytecode VM + VmLimits<br/>src/runtime/bytecode/"]
    PERCEUS --> IRVM["5c. VM IR de Referencia (--ir)<br/>src/runtime/vm/"]
    BCVM --> CRATES["6. Crates Oficiales Desacoplados (crates/nokyma-*)<br/>json, sec, tensor, postgres, mongodb, http, queue, sftp, email, kv"]
    IRVM --> CRATES
```

---

## 2. Mapa del Cargo Workspace (`src/` + `crates/`)

### Compilador Core (`src/`)
- **`frontend/`**: `loader.rs` (con auditoría automática `ProjectPolicy`), `lexer.rs` (`///` doc-comments), `ast.rs` y `parser/`.
- **`semantic/typecheck/`**: tipos, interfaces Liskov, `let _ =` seguro, `http_json` polimórfico y verificación de las **141 primitivas**.
- **`ir/`**: `lower/` (preservando `IrType` real en parámetros/retornos) y `perceus.rs` (`Dup`/`Drop`/`Move`).
- **`codegen/`** (`c_runtime.rs`, `c_emit.rs`, `mod.rs`): **Backend Nativo Ahead-of-Time (`nokymac build --native`)** con especialización escalar sin boxing (`nk_raw_*`) y kernels `Matrix` SIMD por bloques (`32x32`). Ver [benchmarks medidos](benchmarks.md).
- **`pkg/`** (`ast_hash.rs`, `manifest.rs`, `policy.rs`): hash canónico AST (`SHA-256` inmune a comentarios), firmado `Ed25519` (`nokymac pkg`) y políticas declarativas `nokyma.policy.json`.
- **`runtime/`**, **`mcp/`** y **`docgen/`**: `BytecodeVm`, `VirtualMachine` IR, servidor MCP JSON-RPC 2.0 y generador OpenAPI 3.1 + corpus JSONL.

### Crates Oficiales sin Dependencias Externas ([`crates/`](../../crates/README.md))
| Crate | Responsabilidad |
| :--- | :--- |
| `crates/nokyma-json` | Parser de pasada única y serializador canónico RFC 8259 (`JsonVal`). |
| `crates/nokyma-sec` | `FsCap`, `NetCap`, `EnvCap`, `ConfigCap`, `SHA-256`, `SHA-512`, `HMAC-SHA256`, **`Ed25519` (RFC 8032)** y sobres `NKE1:`. |
| `crates/nokyma-tensor` | `MatrixData` 2D (reutilización *in-place* Perceus + *cache tiling* 32x32 + SIMD paralelo) y tensores N-dimensionales `TensorNd`. |
| `crates/nokyma-postgres` | Driver binario PostgreSQL v3.0 (`SCRAM-SHA-256`), **pool de conexiones**, consultas asíncronas y `unique PgTx` (`ROLLBACK` en `Drop`). |
| `crates/nokyma-mongodb` | Driver binario MongoDB `OP_MSG` + `BSON` con **pool de sockets TCP** y comandos asíncronos CQRS. |
| `crates/nokyma-http` | Servidor y cliente HTTP/1.1 sobre TCP con `unique HttpReply` (auto-HTTP 500 en `Drop`). |
| `crates/nokyma-queue` | Cola multi-agente con lease lineal `unique QueueMsg` y *Dead-Letter Queue*. |
| `crates/nokyma-sftp` | Transferencia confinada con verificación lateral `.sha256`. |
| `crates/nokyma-email` | Pasarela SMTP/spool anti-exfiltración con lista blanca de dominios. |
| `crates/nokyma-kv` | Almacén transaccional en memoria con `unique KvTx` (`ROLLBACK` en `Drop`) y snapshots. |
