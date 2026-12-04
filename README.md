# Nokyma (`nokymac` — Fases 1, 2 y 3 Completadas ✅) — El Lenguaje y Plataforma **AI-Native**

> **Un lenguaje pensado para millones de agentes LLM, ejecutado a velocidad óptima de máquina y auditable de un vistazo por el ser humano.**
> **Cero magia. Cero Garbage Collector. Cero lifetimes. Cero autoridad ambiental. Cero re-parseos JSON. Servidor MCP nativo integrado.**

Durante décadas, C, C++, Java, Python o PHP se diseñaron bajo el mismo paradigma: *un lenguaje pensado para humanos para ejecutarse en máquinas*, con **autoridad ambiental ilimitada** (cualquier función importada puede abrir ficheros, conexiones de red o mutar memoria compartida en secreto).

**Nokyma (`.nk`)** invierte ese paradigma desde la raíz: es un lenguaje y runtime escrito en Rust pensado para que **agentes LLM generen, verifiquen e intercambien software empresarial de alto rendimiento sin alucinaciones, sin fugas de recursos y blindados frente a agentes intrusos**, manteniendo un código vertical que cualquier ingeniero humano lee como un libro de arriba abajo.

---

## 🛡️ ¿Qué hace único a Nokyma para Enjambres de Millones de Agentes y Producción Empresarial?

| Reto Real en Producción | Lenguajes Tradicionales (C++/Java/Python/JS) | **Nokyma (`nokymac` Fases 1–3 ✅)** |
| :--- | :--- | :--- |
| **Agentes intrusos / *Supply-Chain*** | Autoridad ambiental: cualquier librería lee `/etc` o abre sockets | **Object-Capability Security (`FsCap`, `NetCap`, `EnvCap`, `ConfigCap`, `PgCap`, `MongoCap`, `QueueCap`, `SftpCap`, `EmailCap`)**: sin el token en la firma es imposible hacer I/O |
| **Rendimiento JSON / SQL y Ergonomía HTTP** | Re-parseos ocultos, decoradores opacos o cadenas JSON escapadas a mano | **`JsonDoc` de pasada única (`O(log K)` / `O(1)` con cero re-parseo)** + **`pg_query_doc` directo desde wire PostgreSQL** + **`reply \|> http_json(status, Struct)`** con `components.schemas` OpenAPI 3.1 automáticos |
| **Pipelines CI/CD Multi-Stage Empresariales** | YAML frágil propenso a errores de indentación en LLMs o secretos dispersos | **`ConfigCap` jerárquico estricto (`default.json` + `<stage>.json` + `NOKYMA_CFG__*`)** auditado en CI con `nokymac check-config` |
| **Agentes *Man-in-the-Middle* / *Replay*** | JSON sin orden garantizado + validación manual dispersa | **JSON canónico + Sobres `HMAC-SHA256` nativos (`seal_envelope` / `verify_envelope`)** con secuencia anti-*replay* |
| **Agentes alucinados / Bucles infinitos** | Cuelgan el worker o agotan la RAM (*OOM*) | **Presupuestos deterministas en la VM (`--max-steps`, `--max-alloc`)** propagados incluso a hilos hijos (`spawn`) |
| **Fugas de transacciones / sockets / colas** | `try/catch/finally` olvidados dejan locks colgados o pierden mensajes | **Perceus RAII determinista**: un `return` temprano dispara `PERCEUS_DROP`, haciendo **`ROLLBACK` en `PgTx`/`KvTx`**, **HTTP 500 en `HttpReply`** y **reencolado/DLQ en `QueueMsg`** automáticamente |
| **Protocolo con Agentes LLM y Entrenamiento** | El LLM debe leer miles de líneas (riesgo de *prompt-injection*) y docs sin ejemplos | **`nokymac mcp` + `nokymac inspect`** (0 comentarios por defecto), **doctests `///` compilados** y corpus autogenerado **`llms-full.txt` + `llm_training_examples.jsonl`** |

---

## ✨ Ejemplo Real Ejecutable: Parseo Único `JsonDoc` + `http_json` Tipado + `unique PgTx` con Rollback Perceus

```nokyma
type PrecioMascota = Float where value > 0.0
struct Mascota { id: String, name: String, category: String, price: Float, status: String }
struct ApiError { error: String }

/// Valida campos requeridos en O(log K) sobre `JsonDoc` pre-parseado y persiste en PostgreSQL + Outbox.
fn crear_mascota_segura(pg: PgCap, raw_body: String, reply: unique HttpReply) {
    match json_parse(raw_body) {
        JsonParseResult::JsonInvalid(_) => {
            reply |> http_json(400, ApiError { error: "invalid_json" })
        }
        JsonParseResult::JsonOk(doc) => {
            if not jdoc_has_all(doc, ["id", "name", "category", "price"]) {
                reply |> http_json(400, ApiError { error: "missing_required_fields" })
                return
            }
            let tx = pg_begin(pg)
            let precio = jdoc_float(doc, "price")
            if precio <= 0.0 {
                // Salida temprana SIN llamar a pg_commit(tx):
                // Perceus inyecta PERCEUS_DROP(tx) -> ROLLBACK automático en PostgreSQL!
                reply |> http_json(400, ApiError { error: "invalid_price_rolled_back" })
                return
            }
            let m = Mascota {
                id: jdoc_str(doc, "id"),
                name: jdoc_str(doc, "name"),
                category: jdoc_str(doc, "category"),
                price: precio,
                status: jdoc_str_or(doc, "status", "available")
            }
            let tx2 = pg_tx_exec(tx, "INSERT INTO pets (id, payload) VALUES ($1, $2)", [m.id, json_stringify(m)])
            let _ = pg_commit(tx2)
            reply |> http_json(201, m)
        }
    }
}
```

---

## 🗺️ Estado Estratégico del Proyecto ([`ROADMAP.md`](ROADMAP.md))

```mermaid
flowchart LR
    F1["Fase 1 ✅ COMPLETADA<br/>Compilador nokymac v1.0<br/>(Perceus, Linealidad, Contratos,<br/>ADTs/match, Share-Nothing, Bytecode VM)"] --> F2["Fase 2 ✅ COMPLETADA<br/>Runtime AI-Native, CQRS & MCP<br/>(interface/impl, Caps, Matrix f64,<br/>PG v3 + Outbox + Mongo CQRS, Docker, MCP)"]
    F2 --> F3["Fase 3 ✅ COMPLETADA<br/>Ergonomía, Config CI/CD, JsonDoc O(1) & Corpus LLM<br/>(http_json + OpenAPI Schemas, ConfigCap,<br/>Doc-Comments ///, JsonDoc + pg_query_doc, JSONL)"]
    F3 --> F4["Fase 4 🔭 PRÓXIMO HORIZONTE<br/>Separación Multi-Repo + Nativo AOT/GPU<br/>(Crates dedicados, Backend Cranelift/GPU,<br/>Registro Criptográfico de Paquetes)"]
```

Consulta la trazabilidad completa vinculada a Issues y Milestones de GitHub en [**`ROADMAP.md`**](ROADMAP.md).

---

## 📚 Documentación Dual, Portal de API y Corpus de Entrenamiento LLM

### 📖 Referencia de API, OpenAPI 3.1 y Corpus LLM ([`docs/api/`](docs/api/)) — *Autogenerado por `nokymac doc` + GitHub Pages*
- [**Portal Interactivo HTML (`docs/api/index.html`)**](docs/api/index.html) — Buscador instantáneo de las **138 primitivas nativas** (con parámetros nombrados y ejemplos compilados), contratos `.nk` y rutas REST (`https://matienzar.github.io/nokymac/`).
- [**Especificación OpenAPI 3.1 (`docs/api/openapi.json`)**](docs/api/openapi.json) — Con `components.schemas` reales extraídos estáticamente de los `struct` usados en `http_json`.
- [**Corpus RAG / Fine-Tuning para LLMs (`llms.txt`, `llms-full.txt`, `llm_training_examples.jsonl`)**](docs/api/llms.txt) — Especificación consolidada y dataset JSONL verificado por el compilador listo para ingesta o SFT.
- [**Referencia Completa Stdlib (`docs/api/stdlib_reference.md`)**](docs/api/stdlib_reference.md) y [**Manifiestos de Módulos (`docs/api/modules_reference.md`)**](docs/api/modules_reference.md).

### 👤 Para Humanos ([`docs/human_ready/`](docs/human_ready/))
- [**Filosofía AI-First**](docs/human_ready/philosophy.md) · [**Tutorial Rápido**](docs/human_ready/tutorial.md) · [**Manual de Referencia del Lenguaje (LRM)**](docs/human_ready/language_reference.md) · [**Arquitectura del Compilador y Runtime**](docs/human_ready/architecture.md) · [**Plan Estratégico y Guía de Contribución**](docs/human_ready/roadmap_and_contributing.md).

### 🤖 Para Agentes de IA y LLMs ([`docs/ai_ready/`](docs/ai_ready/))
- [**Índice AI-Ready (`docs/ai_ready/README.md`)**](docs/ai_ready/README.md) · [**System Prompt y Catálogo Stdlib**](docs/ai_ready/system_prompt.md) · [**Gramática EBNF**](docs/ai_ready/grammar.ebnf) · [**Reglas de Memoria Perceus**](docs/ai_ready/memory_rules.md) · [**Contrato CLI, `check-config` y MCP**](docs/ai_ready/diagnostics_and_cli.md).

---

## 🐳 Entorno Docker Full-Stack: PetShop CRUD (PostgreSQL 16 + Outbox + MongoDB 7 CQRS)

El repositorio incluye [`Dockerfile`](Dockerfile) *multi-stage* sin privilegios (`non-root`), [`docker-compose.yml`](docker-compose.yml) y configuración multi-stage [`demo/pet_shop/config/`](demo/pet_shop/config/) listos para levantar el microservicio completo [`demo/pet_shop/`](demo/pet_shop/README.md):

```bash
# Validar configuración CI/CD (dev / staging / prod) y levantar stack Docker
cargo run -- check-config demo/pet_shop/config prod
docker compose up -d --build

# Crear mascota (json_parse único -> INSERT PostgreSQL + Outbox en unique PgTx -> Relay O(N) pg_query_doc a MongoDB)
curl -X POST http://127.0.0.1:8080/pets \
  -H "X-Nokyma-Token: nokyma-petshop-hmac-secret-2026" \
  -d '{"id":"pet-01","name":"Luna","category":"cat","price":120.5,"status":"available"}'

# Leer desde la proyección CQRS en MongoDB 7
curl http://127.0.0.1:8080/pets/pet-01
```

## 🚀 Uso Rápido del CLI, Doctests, Corpus API Docs y Servidor MCP

**Único requisito:** Rust (`cargo`) — **cero dependencias opacas** (solo `logos` y `serde` en `Cargo.toml`).

```bash
# 1. Ejecutar las 19 suites modulares de integración + doctests Rust (con PostgreSQL + MongoDB reales)
REQUIRE_DB_TESTS=1 cargo test

# 2. Compilar doctests /// .nk y autogenerar Portal HTML, OpenAPI 3.1, Markdown y Corpus JSONL
cargo run -- doc --out docs/api demo

# 3. Extraer el Manifiesto AI-First de un módulo (0 comentarios por defecto; --with-docs opcional)
cargo run -- inspect demo/pet_shop/domain.nk
cargo run -- inspect --json demo/pet_shop/server.nk

# 4. Iniciar el servidor oficial Model Context Protocol (MCP) JSON-RPC 2.0 sobre stdio
cargo run -- mcp
```

---

## 🤝 Buscamos Apoyos y Colaboradores

Nokyma demuestra con código real, bases de datos en producción (PostgreSQL + MongoDB), configuración CI/CD multi-stage y más de 100 tests automatizados que otro paradigma de programación para la era de los agentes IA es posible. Revisa [`ROADMAP.md`](ROADMAP.md) y [`docs/human_ready/roadmap_and_contributing.md`](docs/human_ready/roadmap_and_contributing.md) o conecta directamente tu agente IA a `nokymac mcp`.