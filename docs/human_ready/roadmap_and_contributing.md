# Plan Estratégico y Guía de Contribución (`nokymac`)

Este documento define el **norte a corto, medio y largo plazo** de Nokyma, cómo medimos el progreso y cómo cualquier persona (o agente IA) puede sumarse al proyecto.

---

## 1. Dónde estamos hoy (`nokymac v1.0` ✅)

El compilador base está **completado, modularizado y verificado con 63 tests de integración** (0 dependencias pesadas más allá de `logos` y `serde`):

| Capacidad | Estado | Evidencia en el repositorio |
| :--- | :---: | :--- |
| Frontend LL(1) + Módulos `import` (diamante + ciclos) | ✅ | [`src/frontend/`](../../src/frontend/) |
| Tipado estricto, inmutabilidad (`mut`), `while`/`break`/`continue`, `Float`/`String`/`%` | ✅ | [`tests/hito4_core_and_contracts.rs`](../../tests/hito4_core_and_contracts.rs) |
| `List[T]`, Tipos Suma (ADTs) y `match` exhaustivo | ✅ | [`tests/hito5_lists_adts_match.rs`](../../tests/hito5_lists_adts_match.rs) |
| Linealidad estricta (`unique`/`borrow`), Perceus (`Dup`/`Drop`/`Move`) y Tipos Refinados | ✅ | [`tests/hito6_linearity_perceus_refinements.rs`](../../tests/hito6_linearity_perceus_refinements.rs) |
| Concurrencia Share-Nothing real (`task`, `Channel[T]`, `spawn`, `sync`) | ✅ | [`tests/hito7_concurrency_channels.rs`](../../tests/hito7_concurrency_channels.rs) |
| Stdlib mínima, Diagnósticos `--json`, `disasm` y **Bytecode VM v1.0** | ✅ | [`tests/hito8_modules_diagnostics_bytecode.rs`](../../tests/hito8_modules_diagnostics_bytecode.rs) |

---

## 2. Hoja de Ruta Estratégica (Medio y Largo Plazo)

### Fase 2 (Medio Plazo): El Framework AI-Ready Vertical (`nokyma-web` / Runtime Host)
**Objetivo:** Demostrar el poder de Nokyma construyendo servicios backend reales sin magia (el caso de referencia conceptual está en [`demo/pet_shop/create_pet.nk`](../../demo/pet_shop/create_pet.nk)).

1. **Capa Host / FFI Extensible en Rust:**
   - Registro seguro de funciones nativas y recursos opacos lineales (`unique DbConnection`, `unique DbTransaction`, `HttpRequest`, `HttpResponse`).
   - Hooks de `Drop` conectados a Perceus: si un `unique DbTransaction` muere por salida temprana (`return`) sin haber sido consumido por `commit(tx)`, el runtime ejecuta `ROLLBACK` automáticamente.
2. **Primitivas de Producto Real:**
   - Serialización/deserialización JSON tipada a `struct` y ADTs (`parse_json`, `to_json`).
   - Servidor HTTP vertical donde cada ruta es una función explícita `(unique req: HttpRequest, unique db: DbConnection) -> HttpResponse`.
   - Driver SQL parametrizado explícito (cero ORM mágico, consultas auditables a simple vista).
3. **Contratos como Documentación Viva:**
   - Generación automática de esquemas OpenAPI / JSON Schema directamente a partir de los `struct`, ADTs y tipos refinados (`where`).

### Fase 3 (Largo Plazo): Tooling AI-Native y Rendimiento Nativo (`v2.0`)
**Objetivo:** Convertir Nokyma en un estándar de productividad para equipos humano+IA y cargas de trabajo exigentes.

1. **Servidor LSP + MCP (Model Context Protocol) Nativo:**
   - Exponer el analizador de `nokymac` directamente como herramientas MCP para agentes de IA (consulta de símbolos, verificación incremental, inspección de contratos y visualización de *liveness* Perceus).
2. **Backend Nativo (`v2.0` sobre el mismo `Nokyma IR`):**
   - Compilación Ahead-of-Time (Cranelift o codegen Rust/C) aprovechando que `Nokyma IR` ya contiene las primitivas `Dup`/`Drop`/`Move` listas para emitir código nativo sin GC.
3. **Ecosistema y Benchmarks Abiertos:**
   - Gestor de módulos/paquetes con grafo determinista y lockfile auditable.
   - Suite pública de benchmarks comparando **tasa de éxito al primer intento de LLMs**, consumo de tokens por tarea y rendimiento en runtime frente a stacks tradicionales.

---

## 3. Principios de Diseño (Reglas del Proyecto)

Toda contribución o propuesta de evolución debe respetar estas reglas:

1. **Cero Magia Implícita:** Si una característica oculta flujo de control, estado global o dependencias, no pertenece a Nokyma.
2. **Modularidad Estricta en el Compilador:** Evitar archivos monolíticos. Cada fase y sub-responsabilidad vive en un módulo pequeño y enfocado (ej. `typecheck/linearity.rs`, `bytecode/compiler.rs`).
3. **Paridad y Verificabilidad:** Toda nueva funcionalidad del lenguaje debe incluir tests en `tests/`, actualizar la documentación en `docs/human_ready/` **y** `docs/ai_ready/`, y mantener `cargo test` en verde con 0 warnings.
4. **Cero Dependencias Innecesarias:** Mantener compilaciones sub-segundo en Rust y un árbol de dependencias mínimo y auditable.

---

## 4. Cómo Colaborar (Humanos y Agentes IA)

### Áreas donde buscamos apoyo ahora mismo
- **Diseño de la Capa Host/FFI (Fase 2):** definir el trait de recursos lineales con `Drop` determinista (para `DbTransaction`, sockets, archivos).
- **Ampliación de la Stdlib:** utilidades de `String`, `List[T]` (`map`/`filter` o iteración ergonómica), manejo de archivos y reloj/tiempos.
- **Mejora de Diagnósticos Multi-Archivo:** propagar el `file_id` real en cada `Span` del AST para que un error de tipos dentro de un archivo importado apunte exactamente al archivo importado y no al punto de entrada.
- **Benchmarks con Agentes IA:** medir cómo distintos LLMs escriben Nokyma usando `docs/ai_ready/` + `nokymac check --json`.
- **Demos y Casos de Uso:** pequeños servicios, algoritmos concurrentes o validadores de dominio en `demo/`.

### Flujo recomendado para tu primera contribución
1. Clona el repositorio y verifica que todo pasa:
   ```bash
   cargo test
   ```
2. Lee [`architecture.md`](architecture.md) para ubicar en qué módulo vive cada responsabilidad.
3. Si trabajas asistido por un agente de IA, apúntale primero a [`docs/ai_ready/README.md`](../ai_ready/README.md) para que respete todas las invariantes desde el primer minuto.
4. Abre un *Issue* o *Pull Request* con:
   - Explicación breve del objetivo y por qué encaja con la filosofía AI-First.
   - Tests automatizados cubriendo el caso feliz y los casos de error.
   - Actualización de `docs/human_ready/` y `docs/ai_ready/` si cambias sintaxis, semántica o CLI.
