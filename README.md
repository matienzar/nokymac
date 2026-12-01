# Nokyma (`nokymac` v2.0-rc / Fase 2 Completada) — El Lenguaje y Plataforma **AI-Native**

> **Un lenguaje pensado para millones de agentes LLM, ejecutado a velocidad de máquina y auditable de un vistazo por el ser humano.**
> **Cero magia. Cero Garbage Collector. Cero lifetimes. Cero autoridad ambiental. Servidor MCP nativo integrado.**

Durante décadas, C, C++, Java, Python o PHP se diseñaron bajo el mismo paradigma: *un lenguaje pensado para humanos para ejecutarse en máquinas*, con **autoridad ambiental ilimitada** (cualquier función importada puede abrir ficheros, conexiones de red o mutar memoria compartida en secreto).

**Nokyma (`.nk`)** invierte ese paradigma desde la raíz: es un lenguaje y runtime escrito en Rust pensado para que **agentes LLM generen, verifiquen e intercambien software complejo sin alucinaciones, sin fugas de recursos y blindados frente a agentes intrusos**, manteniendo un código vertical que cualquier ingeniero humano lee como un libro de arriba abajo.

---

## 🛡️ ¿Qué hace único a Nokyma para Enjambres de Millones de Agentes?

| Reto Real en Producción | Lenguajes Tradicionales (C++/Java/Python/JS) | **Nokyma (`nokymac` Fase 2 ✅)** |
| :--- | :--- | :--- |
| **Agentes intrusos / *Supply-Chain*** | Autoridad ambiental: cualquier librería lee `/etc` o abre sockets | **Object-Capability Security (`FsCap`, `NetCap`, `QueueCap`, `SftpCap`, `EmailCap`)**: sin el token en la firma es imposible hacer I/O |
| **Agentes *Man-in-the-Middle* / *Replay*** | JSON sin orden garantizado + validación manual dispersa | **JSON canónico + Sobres `HMAC-SHA256` nativos (`seal_envelope` / `verify_envelope`)** con secuencia anti-*replay* |
| **Agentes alucinados / Bucles infinitos** | Cuelgan el worker o agotan la RAM (*OOM*) | **Presupuestos deterministas en la VM (`--max-steps`, `--max-alloc`)** propagados incluso a hilos hijos (`spawn`) |
| **Fugas de transacciones / sockets / colas** | `try/catch/finally` olvidados dejan locks colgados o pierden mensajes | **Perceus RAII determinista**: un `return` temprano dispara `PERCEUS_DROP`, haciendo **`ROLLBACK` en `KvTx`**, **HTTP 500 en `HttpReply`** y **reencolado/DLQ en `QueueMsg`** automáticamente |
| **Álgebra y Matrices (CPU/RAM)** | Copias innecesarias en Python o punteros inseguros en C++ | **`Matrix` 2D contigua (`f64`)** donde el `Move` de Perceus reutiliza el buffer *in-place* con **0 realojamientos** |
| **Protocolo con Agentes LLM y Coste de Tokens** | El LLM debe leer miles de líneas de código (riesgo de *prompt-injection*) | **`nokymac mcp` (JSON-RPC 2.0 `stdio`) + `nokymac inspect`**: extrae interfaces, contratos y perfil de capacidades sin cuerpos ni comentarios |

---

## ✨ Ejemplo Real Ejecutable Hoy (Interfaces + Contratos + Transacción con Rollback Perceus)

```nokyma
type PrecioValido = Float where value > 0.0

interface ValidadorOrden {
    fn es_valida(borrow self: Self, monto: PrecioValido) -> Bool
        requires monto > 0.0
}

struct ReglaComercio { maximo: Float }

impl ValidadorOrden for ReglaComercio {
    fn es_valida(borrow self: Self, monto: PrecioValido) -> Bool {
        return monto <= self.maximo
    }
}

fn registrar_orden(store: KvStore, regla: ReglaComercio, id: String, monto: PrecioValido) -> String {
    let tx = kv_begin(store)
    let tx = kv_tx_put(tx, "orden:" + id, to_string(monto))

    if not regla.es_valida(monto) {
        // Salida temprana SIN llamar a kv_commit(tx):
        // El compilador inyecta PERCEUS_DROP tx -> ROLLBACK automático instantáneo!
        return "RECHAZADA"
    }

    let ok = kv_commit(tx)
    return "CONFIRMADA"
}

fn main() -> String {
    let store = kv_open()
    let regla = ReglaComercio { maximo: 500.0 }
    let r1 = registrar_orden(store, regla, "A1", 999.0)
    let r2 = registrar_orden(store, regla, "A2", 120.0)
    return r1 + "|" + r2 + "|commits=" + to_string(kv_commit_count(store)) + ",rollbacks=" + to_string(kv_rollback_count(store))
}
```

---

## 🗺️ Estado Estratégico del Proyecto

```mermaid
flowchart LR
    F1["Fase 1 ✅ COMPLETADA<br/>Compilador nokymac v1.0<br/>(Perceus, Linealidad, Contratos,<br/>ADTs/match, Share-Nothing, Bytecode VM)"] --> F2["Fase 2 ✅ COMPLETADA<br/>Runtime AI-Native, Interfaces, MCP y Protocolos<br/>(interface/impl, Caps, HMAC-SHA256, Matrix f64,<br/>FsCap/JSON/KvTx, HTTP/Queue/SFTP/Email, MCP)"]
    F2 --> F3["Fase 3 🔭 PRÓXIMA FRONTERA<br/>Separación Multi-Repo + Nativo AOT<br/>(Extracción de crates por protocolo,<br/>Backend Cranelift/GPU, Registro de Paquetes Firmados)"]
```

- **Fase 1 (`nokymac v1.0` — Completada ✅):** Lenguaje core completo, `while`/`break`/`continue`, inmutabilidad `mut`, `List[T]`, ADTs + `match` exhaustivo, linealidad estricta `unique`/`borrow`, optimizador Perceus (`Dup`/`Drop`/`Move`), concurrencia real en hilos OS (`task`/`Channel[T]`/`spawn`/`sync`), módulos `import`, diagnósticos `--json` y **Bytecode VM**.
- **Fase 2 (Runtime AI-Native, Seguridad Multi-Agente, Matrices, Protocolos y MCP — Completada ✅):**
  - **Interfaces de primera clase (`interface` / `impl`)** con `Self`, despacho estático sin vtables y **herencia obligatoria Liskov de contratos `requires`/`ensures`**.
  - **Seguridad Multi-Agente:** capacidades confinadas (`FsCap`, `NetCap`, `QueueCap`, `SftpCap`, `EmailCap`), criptografía pura en Rust (`SHA-256` FIPS 180-4, `HMAC-SHA256` RFC 2104, sobres autenticados anti-MITM y anti-*replay*), y cuotas `VmLimits` (`--max-steps`, `--max-alloc`).
  - **Motor Matricial 2D (`Matrix`):** buffers `f64` contiguos con multiplicación cache-friendly `i-k-j` y reutilización *in-place* cero-copia guiada por Perceus.
  - **Persistencia, JSON Canónico y Protocolos:** ficheros atómicos sandboxed, JSON RFC 8259 canónico, transacciones `KvTx` con rollback en `Drop`, HTTP/1.1 real sobre TCP con auto-500 en `Drop`, colas con auto-reencolado + *Dead-Letter Queue*, SFTP con sidecar SHA-256 y Email anti-exfiltración.
  - **MCP Nativo e Introspección (`nokymac mcp` + `nokymac inspect`):** servidor JSON-RPC 2.0 sobre `stdio` e inspector semántico inmune a *prompt-injection* en comentarios.
- **Fase 3 (Próxima etapa):** Extraer los módulos maduros de [`src/stdlib/`](src/stdlib/) a repositorios dedicados (`nokyma-tensor`, `nokyma-http`, `nokyma-sftp`, `nokyma-email`, `nokyma-queue`), compilación nativa AOT / aceleración GPU sobre `Nokyma IR`, y registro criptográfico de paquetes entre agentes.

---

## 📚 Documentación Dual y Portal de API Autogenerado

### 📖 Referencia de API y OpenAPI 3.1 ([`docs/api/`](docs/api/)) — *Autogenerado por `nokymac doc` + GitHub Pages*
- [**Portal Interactivo HTML (`docs/api/index.html`)**](docs/api/index.html) — Buscador instantáneo de primitivas nativas, contratos `.nk` y rutas REST (desplegado automáticamente en GitHub Pages vía [`.github/workflows/ci_and_apidocs.yml`](.github/workflows/ci_and_apidocs.yml)).
- [**Especificación OpenAPI 3.1 (`docs/api/openapi.json`)**](docs/api/openapi.json) — Extraída estáticamente del AST de [`demo/pet_shop/handlers.nk`](demo/pet_shop/handlers.nk) sin decoradores ni magia.
- [**Referencia Completa Stdlib (`docs/api/stdlib_reference.md`)**](docs/api/stdlib_reference.md) — Las 113 primitivas, capacidades (`FsCap`, `NetCap`, `EnvCap`, `PgCap`, `MongoCap`) y tipos lineales (`unique PgTx`, `KvTx`, `HttpReply`, `QueueMsg`, `Matrix`).
- [**Manifiestos de Módulos (`docs/api/modules_reference.md`)**](docs/api/modules_reference.md) — Interfaces Liskov, tipos refinados y perfiles de capacidades auditados.

### 👤 Para Humanos ([`docs/human_ready/`](docs/human_ready/))
- [**Filosofía AI-First**](docs/human_ready/philosophy.md) — Por qué superar la autoridad ambiental, la magia implícita y los lifetimes manuales.
- [**Tutorial Rápido (Quickstart)**](docs/human_ready/tutorial.md) — Recorrido práctico desde contratos e interfaces hasta concurrencia, matrices y MCP.
- [**Manual de Referencia del Lenguaje (LRM)**](docs/human_ready/language_reference.md) — Especificación completa del lenguaje y catálogo de capacidades/stdlib de Fase 2.
- [**Arquitectura del Compilador y Runtime**](docs/human_ready/architecture.md) — Pipeline completo y mapa modular de `src/frontend/`, `src/semantic/`, `src/ir/`, `src/runtime/`, `src/stdlib/`, `src/mcp/` y `src/docgen/`.
- [**Plan Estratégico y Guía de Contribución**](docs/human_ready/roadmap_and_contributing.md) — Hoja de ruta hacia la extracción multi-repo (Fase 3) y cómo colaborar.

### 🤖 Para Agentes de IA y LLMs ([`docs/ai_ready/`](docs/ai_ready/))
Contexto de alta densidad y cero ruido pensado para consumo directo por agentes:
- [**Índice de Entrada para Agentes (`docs/ai_ready/README.md`)**](docs/ai_ready/README.md) — Enrutamiento rápido de contexto e invariantes de ingeniería.
- [**System Prompt y Catálogo Stdlib Completo**](docs/ai_ready/system_prompt.md) — Reglas sintácticas exactas, firmas PostgreSQL/MongoDB/HTTP/Matrices y corrección de errores típicos.
- [**Gramática Formal EBNF**](docs/ai_ready/grammar.ebnf) — Gramática LL(1) 1:1 con el parser actual (incluyendo `interface` e `impl`).
- [**Reglas de Memoria Perceus, Capacidades y Concurrencia**](docs/ai_ready/memory_rules.md) — Semántica formal de `Drop` transaccional (`PgTx`, `KvTx`, `HttpReply`, `QueueMsg`) e in-place `Matrix`.
- [**Contrato CLI, `inspect`, `doc` y Servidor MCP**](docs/ai_ready/diagnostics_and_cli.md) — Esquemas JSON de `check --json`, `inspect --json`, `doc` y herramientas JSON-RPC 2.0 de `nokymac mcp`.

---

## 🐳 Entorno Docker Full-Stack: PetShop CRUD (PostgreSQL 16 + Outbox + MongoDB 7 CQRS)

El repositorio incluye un [`Dockerfile`](Dockerfile) *multi-stage* sin privilegios (`non-root`) y [`docker-compose.yml`](docker-compose.yml) listos para levantar el microservicio completo [`demo/pet_shop/`](demo/pet_shop/README.md):

```bash
# Levantar PostgreSQL 16 (Write + Outbox), MongoDB 7 (CQRS Read) y PetShop REST API en :8080
docker compose up -d --build

# Crear mascota (INSERT en PostgreSQL + outbox_events dentro de unique PgTx -> Relay idempotente a MongoDB)
curl -X POST http://127.0.0.1:8080/pets \
  -H "X-Nokyma-Token: nokyma-petshop-hmac-secret-2026" \
  -d '{"id":"pet-01","name":"Luna","category":"cat","price":120.5,"status":"available"}'

# Leer desde la proyección CQRS en MongoDB 7
curl http://127.0.0.1:8080/pets/pet-01
```

## 🚀 Uso Rápido del CLI, Generador de API Docs y Servidor MCP

**Único requisito:** Rust (`cargo`) — **cero dependencias opacas** (solo `logos` y `serde` en `Cargo.toml`).

```bash
# 1. Ejecutar toda la batería modular de pruebas (92 tests de integración en 14 suites)
cargo test

# 2. Autogenerar Portal HTML, OpenAPI 3.1 JSON y Referencia Markdown de API
cargo run -- doc --out docs/api demo

# 3. Extraer el Manifiesto AI-First de un módulo (interfaces, contratos y capacidades, 0 ruido)
cargo run -- inspect demo/pet_shop/domain.nk
cargo run -- inspect --json demo/pet_shop/server.nk

# 4. Ejecutar verificación E2E contra PostgreSQL 16 + MongoDB 7 reales
cargo run -- run demo/pet_shop/e2e_verify.nk

# 5. Iniciar el servidor oficial Model Context Protocol (MCP) JSON-RPC 2.0 sobre stdio
cargo run -- mcp
```

### Catálogo de Demos Ejecutables (`demo/`)

| Demo | Qué demuestra | Comando |
| :--- | :--- | :--- |
| [`hello_world.nk`](demo/hello_world.nk) | Pipelines `\|>`, `requires`/`ensures`, `unique`, `spawn`/`sync` | `cargo run -- run demo/hello_world.nk` |
| [`loop_and_contracts.nk`](demo/loop_and_contracts.nk) | `while`, `break`/`continue`, `else if`, `Float`/`String`, `struct` | `cargo run -- run demo/loop_and_contracts.nk` |
| [`result_and_lists.nk`](demo/result_and_lists.nk) | `List[T]`, Tipos Suma (ADTs) y `match` exhaustivo | `cargo run -- run demo/result_and_lists.nk` |
| [`linearity_and_refinements.nk`](demo/linearity_and_refinements.nk) | Tipos refinados (`where value > 0`), `unique` vs `borrow`, Perceus | `cargo run -- run demo/linearity_and_refinements.nk` |
| [`concurrent_pipeline.nk`](demo/concurrent_pipeline.nk) | `task`, `Channel[T]`, hilos OS paralelos y barrera estructurada `sync` | `cargo run -- run demo/concurrent_pipeline.nk` |
| [`modular_app/main.nk`](demo/modular_app/main.nk) | Multi-archivo (`import`), stdlib y Bytecode VM | `cargo run -- run demo/modular_app/main.nk` |
| [`interfaces_and_contracts/main.nk`](demo/interfaces_and_contracts/main.nk) | `interface` / `impl`, `Self`, herencia Liskov de contratos | `cargo run -- run demo/interfaces_and_contracts/main.nk` |
| [`secure_agents/main.nk`](demo/secure_agents/main.nk) | Sobres `HMAC-SHA256` bloqueando ataques MITM y *replay* entre agentes | `cargo run -- run demo/secure_agents/main.nk` |
| [`matrix_compute/main.nk`](demo/matrix_compute/main.nk) | Álgebra `Matrix` 2D contigua, Perceus *in-place* e inferencia paralela | `cargo run -- run demo/matrix_compute/main.nk` |
| [`transactional_pet_shop/main.nk`](demo/transactional_pet_shop/main.nk) | Transacciones lineales en memoria (`KvTx`) con `ROLLBACK` automático en `Drop` | `cargo run -- run demo/transactional_pet_shop/main.nk` |
| [`multi_agent_mesh/main.nk`](demo/multi_agent_mesh/main.nk) | Microservicio HTTP/1.1 real + Cola transaccional + `KvStore` | `cargo run -- run demo/multi_agent_mesh/main.nk` |
| [`mcp_agent_contracts/main.nk`](demo/mcp_agent_contracts/main.nk) | Herramienta pura lista para `nokymac inspect` y `nokymac mcp` | `cargo run -- inspect demo/mcp_agent_contracts/main.nk` |
| **[`pet_shop/`](demo/pet_shop/README.md)** | **CRUD REST Full-Stack: PostgreSQL (`unique PgTx` + Outbox) + MongoDB CQRS + Docker** | `cargo run -- run demo/pet_shop/e2e_verify.nk` |

---

## 🤝 Buscamos Apoyos y Colaboradores

Nokyma demuestra con código real, bases de datos en producción (PostgreSQL + MongoDB) y 92 tests de extremo a extremo que otro paradigma de programación para la era de los agentes IA es posible. Consulta [**Plan Estratégico y Guía de Contribución**](docs/human_ready/roadmap_and_contributing.md) o conecta directamente tu agente IA a `nokymac mcp` y [`docs/ai_ready/README.md`](docs/ai_ready/README.md).