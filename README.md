# Nokyma (`nokymac` Compiler v1.0)

Nokyma (`.nk`) es un lenguaje de programación de sistemas diseñado desde cero con una filosofía **AI-First**. Prioriza la claridad radical, la seguridad por defecto y el rendimiento sin fricción, eliminando la ambigüedad sintáctica para que tanto humanos como agentes de IA (LLMs) puedan generar, analizar y refactorizar código de forma determinista.

El compilador de referencia, `nokymac` (**v1.0 completada ✅**), está escrito en Rust e incluye un compilador a bytecode y una **Bytecode VM de pila** lista para servir de base a frameworks AI-Ready.

## Filosofía Core

1. **AI-First (Cero Magia):** Sin ORMs ocultos, sin middlewares opacos, sin inyección de dependencias reflexiva. Todo el contexto es explícito, incluyendo diagnósticos estructurados `--json` para bucles de autocorrección de agentes IA.
2. **Memoria Perceus (Cero GC, Cero Lifetimes):** Gestión de memoria determinista en tiempo de compilación. El compilador analiza el flujo inverso (*liveness*) e inyecta operaciones de incremento (`Dup`), destrucción (`Drop`) y consumo destructivo (`Move`) automáticamente.
3. **Concurrencia Share-Nothing:** Memoria aislada por hilo (`task`, `spawn`, `sync`) y comunicación exclusiva por canales tipados (`Channel[T]`) con movimiento de propiedad (`unique`).
4. **Contratos Estáticos y Tipos Refinados:** Cláusulas `requires`/`ensures` y tipos refinados (`type X = T where value > 0`) validados estáticamente y verificados en ejecución.
5. **Expresiones basadas en bloques:** Las sentencias de control como `if`/`else if`/`else` y `match` actúan como expresiones funcionales con validación estricta de tipos entre ramas (respetando ramas divergentes con `return`/`break`/`continue`).
6. **Expresividad Matemática y Stdlib Mínima:** Operadores aritméticos (`+`, `-`, `*`, `/`, `%`), unarios (`not`, `-`) y lógicos (`and`, `or`, `>`, `<`, `>=`, `<=`, `==`, `!=`) sobre `Int`, `Float`, `Bool` y `String` (`.length`), junto con stdlib nativa (`print`, `to_string`, `to_int`, `to_float`).
7. **Inmutabilidad Estricta por Defecto (`mut`):** Todas las variables y parámetros son inmutables por defecto (`let`). Cualquier reasignación o `.push()` exige mutabilidad explícita (`let mut`).
8. **Control de Flujo Iterativo (`while`, `break`, `continue`):** Bucles controlados por condición booleana estricta con análisis de *liveness* de punto fijo en Perceus.
9. **Colecciones, ADTs y Módulos Multi-Archivo:** Listas tipadas (`List[T]`), tipos suma (`type Resultado = Ok(Int) | Err(String)`), `match` exhaustivo e importación determinista entre archivos (`import "ruta.nk"`) con deduplicación y detección de ciclos.

## Arquitectura del Compilador

El pipeline de `nokymac` está diseñado en fases estrictamente aisladas y modularizadas por responsabilidad:

* **Fase 1: Frontend y Módulos (`src/frontend/`) (Completada ✅)**
  * Cargador multi-archivo (`loader.rs`) que resuelve `import "ruta.nk"` relativos de forma determinista, soporta grafos en diamante sin duplicados y detecta ciclos de importación.
  * Lexer determinista (`logos`) con soporte para `import`, `mut`, `while`, `break`, `continue`, `if`/`else if`/`else`, `match`, `::`, `|`, `%`, `struct`, `type`, `task`, `spawn`, `sync`, `requires`/`ensures`.
  * Parser Descendente Recursivo LL(1) modularizado en `parser/` (`mod.rs`, `decl.rs`, `stmt.rs`, `expr.rs`).
* **Fase 2: Type Checker, Linealidad y Concurrencia (`src/semantic/typecheck/`) (Completada ✅)**
  * Modularizado en `mod.rs`, `stmt.rs`, `expr.rs`, `linearity.rs`, `match_check.rs` y `captures.rs`.
  * **Linealidad Estricta (`unique` / `borrow`):** Detección estática de *use-after-move* tras llamadas consumidoras, pipelines, `spawn` y `send(ch, val)`; bloqueo de promoción `borrow → unique` y consumo de `unique` externos dentro de `while`.
  * **Concurrencia Share-Nothing Estática:** Validación de `task` (prohíbe parámetros `borrow`), tipado estricto de `Channel[T]` (`channel()`, `send`, `recv`) y bloqueo de referencias `borrow` en `spawn` y `send`.
  * **Inmutabilidad Estricta, Exhaustividad de `match` y Contratos Estáticos** (`requires`, `ensures` y `where`).
* **Fase 3: Lowering (`src/ir/lower/`) (Completada ✅)**
  * Modularizado en `mod.rs` (lowering AST→IR) y `contracts.rs` (inyección recursiva de `ensures` y sustitución de variables para tipos refinados).
  * Desugaring de pipelines `|>`, `list.push` e inyección automática de `IrStmt::Assert` para contratos y tipos refinados.
* **Fase 4: Optimizador Lineal Perceus (`src/ir/perceus.rs`) (Completada ✅)**
  * Análisis de *Live Variables* (Backward Analysis) con punto fijo en `while`, aislamiento de patrones `match` y evaluación inversa derecha-izquierda.
  * Emisión completa de **`Dup`**, **`Drop`** (incluyendo rollback en ramas `if` y parámetros no usados) y **`Move`** in-place.
* **Fase 5: Backend de Ejecución — Bytecode VM v1.0 (`src/runtime/bytecode/` y `src/runtime/vm/`) (Completada ✅)**
  * **Bytecode Compiler y Bytecode VM (`src/runtime/bytecode/`):** Modularizado en `opcodes.rs` (ISA de pila + desensamblador `disassemble`), `compiler.rs` (compilación plana con parcheo de saltos y desenrollado de ámbitos `match`/`sync`) y `vm.rs` (intérprete de pila plano con frames aislados, `MemoryStats`, contratos y concurrencia en hilos OS).
  * **VM IR de referencia (`src/runtime/vm/`):** Modularizado en `mod.rs`, `concurrency.rs`, `ops.rs`, `match_eval.rs` y `builtins.rs` (compartidos por ambas VMs, accesible vía `--ir`).
* **Diagnósticos AI-Ready (`src/diagnostics.rs`) (Completada ✅)**
  * Traducción de `Span` a `archivo:línea:columna` con fragmento de código y salida JSON determinista (`nokymac check --json`).

## Testing y Validación

Nokyma incluye **63 tests de integración** organizados por hito (`tests/integration.rs`, `tests/hito4_core_and_contracts.rs`, `tests/hito5_lists_adts_match.rs`, `tests/hito6_linearity_perceus_refinements.rs`, `tests/hito7_concurrency_channels.rs` y `tests/hito8_modules_diagnostics_bytecode.rs`):

```bash
cargo test
```

## Uso del CLI (`nokymac`)

```bash
# Validación estática (formato humano o JSON AI-Ready para LLMs)
cargo run -- check demo/modular_app/main.nk
cargo run -- check --json demo/modular_app/main.nk

# Ejecución en la Bytecode VM v1.0 (por defecto)
cargo run -- run demo/hello_world.nk
cargo run -- run demo/loop_and_contracts.nk
cargo run -- run demo/result_and_lists.nk
cargo run -- run demo/linearity_and_refinements.nk
cargo run -- run demo/concurrent_pipeline.nk
cargo run -- run demo/modular_app/main.nk

# Ejecución en la VM IR de referencia (con traza detallada de Perceus y contratos)
cargo run -- run --ir demo/modular_app/main.nk

# Desensamblado del bytecode generado (incluyendo instrucciones PERCEUS_DUP/DROP/MOVE y SPAWN/SYNC)
cargo run -- disasm demo/modular_app/main.nk
```