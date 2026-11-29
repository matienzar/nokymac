# Nokyma (Nokymac Compiler)

Nokyma (`.nk`) es un lenguaje de programación de sistemas diseñado desde cero con una filosofía **AI-First**. Prioriza la claridad radical, la seguridad por defecto y el rendimiento sin fricción, eliminando la ambigüedad sintáctica para que tanto humanos como agentes de IA (LLMs) puedan generar, analizar y refactorizar código de forma determinista.

El compilador de referencia, `nokymac`, está escrito en Rust.

## Filosofía Core

1. **AI-First (Cero Magia):** Sin ORMs ocultos, sin middlewares opacos, sin inyección de dependencias reflexiva. Todo el contexto es explícito.
2. **Memoria Perceus (Cero GC, Cero Lifetimes):** Gestión de memoria determinista en tiempo de compilación. El compilador analiza el flujo inverso (*liveness*) e inyecta operaciones de incremento (`Dup`), destrucción (`Drop`) y consumo destructivo (`Move`) automáticamente.
3. **Concurrencia Share-Nothing:** Memoria aislada por fibra. Paso de mensajes mediante movimiento de propiedad (`unique`).
4. **Contratos Estáticos:** Tipos refinados y cláusulas `requires`/`ensures` para validación formal del comportamiento.
5. **Expresiones basadas en bloques:** Las sentencias de control como `if`/`else if`/`else` actúan como expresiones funcionales con validación estricta de tipos entre ramas (respetando ramas divergentes con `return`/`break`/`continue`).
6. **Expresividad Matemática y de Tipos Primitivos:** Soporte completo de operadores aritméticos (`+`, `-`, `*`, `/`, `%`), unarios (`not`, `-`) y lógicos (`and`, `or`, `>`, `<`, `>=`, `<=`, `==`, `!=`) sobre `Int`, `Float`, `Bool` y `String` (concatenación `+` y `.length`), validados estrictamente en compilación y runtime.
7. **Inmutabilidad Estricta por Defecto (`mut`):** Todas las variables y parámetros son inmutables por defecto (`let`). Cualquier reasignación exige declarar mutabilidad explícita (`let mut`); de lo contrario, el compilador aborta en análisis semántico.
8. **Control de Flujo Iterativo (`while`, `break`, `continue`):** Bucles controlados por condición booleana estricta con `break`/`continue` validados estáticamente, análisis de *liveness* de punto fijo en Perceus y propagación segura de flujos en la VM.
9. **Colecciones y Tipos Algebraicos (`List[T]`, ADTs y `match` exhaustivo):** Listas tipadas (`[a, b]`, `lista[i]`, `.length`, `.push()` restringido a `let mut`), tipos suma (`type Resultado = Ok(Int) | Err(String)`) con constructores `::`, y *pattern matching* verificado estáticamente para exhaustividad.

## Arquitectura del Compilador

El pipeline de `nokymac` está diseñado en fases estrictamente aisladas y modularizadas por responsabilidad:

* **Fase 1: Frontend (`src/frontend/parser/`) (Completada ✅)**
  * Lexer determinista basado en autómatas finitos (`logos`) con soporte para `mut`, `while`, `break`, `continue`, `if`/`else if`/`else`, `match`, `::`, `|`, `%`, `struct`, `type`, `spawn`, `sync`, `requires`/`ensures`.
  * Parser Descendente Recursivo LL(1) modularizado en `mod.rs`, `decl.rs` (tipos suma/structs/funciones), `stmt.rs` y `expr.rs` (literales de lista, indexación, rutas `::`, patrones).
  * Generación de Árbol Sintáctico Abstracto (AST) serializable a JSON.
* **Fase 2: Lowering (`src/ir/lower/`) (Completada ✅)**
  * Modularizado en `mod.rs` (lowering AST→IR) y `contracts.rs` (inyección recursiva de `ensures` y sustitución de variables para tipos refinados).
  * Desugaring sintáctico (aplanado de pipelines `a |> f(b)` a `f(a, b)`, `list.push` a `IrStmt::ListPush`, variantes unitarias en patrones).
  * Inyección automática de `IrStmt::Assert` para **tipos refinados** (`type X = T where pred`) en parámetros, retornos, `let` tipados y reasignaciones.
* **Fase 3: Optimizador Lineal (Completada ✅)**
  * Algoritmo **Perceus** operativo sobre Nokyma IR.
  * Análisis de *Live Variables* (Backward Analysis) con cálculo de **punto fijo para bucles `while`** (incluyendo `break`/`continue`), aislamiento de enlaces de patrones en `match` y evaluación inversa derecha-izquierda.
  * Emisión completa de **`Dup`** (lecturas compartidas no finales), **`Drop`** (variables muertas, ramas no tomadas en `if` para rollback automático y parámetros propios sin uso) y **`Move`** (último uso in-place).
* **Fase 4: Type Checker & Concurrencia (`src/semantic/typecheck/`) (Completada ✅)**
  * Modularizado en `mod.rs` (programa/contratos/tasks/tipos refinados), `stmt.rs` (bloques/mutabilidad/bucles), `expr.rs` (inferencia estricta y canales), `linearity.rs` (propiedad lineal y *use-after-move*), `match_check.rs` (patrones y exhaustividad) y `captures.rs` (Share-Nothing).
  * **Linealidad Estricta (`unique` / `borrow`):** Detección estática de *use-after-move* tras llamadas consumidoras, pipelines, `spawn` y `send(ch, val)`; bloqueo de promoción `borrow → unique` y consumo de `unique` externos dentro de `while`.
  * **Concurrencia Share-Nothing Estática:** Validación de `task` (prohíbe parámetros `borrow`), tipado estricto de `Channel[T]` (`channel()`, `send`, `recv`) y bloqueo de referencias `borrow` en `spawn` y `send`.
  * **Control de Inmutabilidad Estricta**: Bloqueo en tiempo de compilación de reasignaciones y llamadas a `.push()` sobre variables/listas sin `mut`.
  * **Pattern Matching Exhaustivo**: Verificación estática de cobertura total sobre tipos suma, `Bool` y comodín `_` para tipos infinitos.
  * **Validación Estática de Contratos y Tipos Refinados**: Chequeo de tipos en `requires`, `ensures` (`result`) y predicados `where` (`value`).
* **Fase 5: Backend de Ejecución (`src/runtime/vm/`) (Completada ✅)**
  * Modularizado en `mod.rs` (ejecución, `BlockFlow` y `MemoryStats`), `concurrency.rs` (`ChannelHandle` sobre `mpsc`, captura aislada por hilo y barrera estructurada `sync`), `ops.rs` (`Int`, `Float`, `String`, `Bool`), `match_eval.rs` (patrones con restauración de *shadowing*) y `builtins.rs` (funciones nativas y canales).
  * **Concurrencia Real Share-Nothing:** `spawn` ejecuta en hilos reales (`std::thread`) con entornos totalmente aislados; `sync` actúa como barrera de concurrencia estructurada esperando a todos los hilos hijos y propagando errores o violaciones de contrato.
  * Ejecución observable de las primitivas de Perceus (`Dup`, `Drop`, `Move` in-place).
  * **Control de flujo y datos completos**: Bucles `while`/`break`/`continue`, `if`/`else if`/`else`, `match` sobre ADTs y literales, listas dinámicas y propagación segura de `return`.
  * **Design by Contract (Runtime):** Evaluación estricta de aserciones (`requires`, `ensures` y refinamientos de tipo).
  * **Aislamiento de Entorno (Stack Frames):** Llamadas a funciones de usuario gestionadas mediante contextos aislados.

## Contratos Design-by-Contract (`requires`, `ensures` y Tipos Refinados)

- **Precondiciones (`requires`):** Validadas estáticamente en `TypeChecker` e inyectadas como `IrStmt::Assert` al inicio de la función.
- **Postcondiciones (`ensures`):** Validadas estáticamente (ligando `result` al tipo de retorno) e inyectadas antes de cualquier salida (`return` explícito, temprano o expresión implícita).
- **Tipos Refinados (`type PositiveInt = Int where value > 0`):** Predicado validado estáticamente como `Bool` y verificado en runtime en parámetros, retornos, `let` tipados y reasignaciones.

## Testing y Validación

Nokyma incluye baterías de tests de integración organizadas por hito (`tests/integration.rs`, `tests/hito4_core_and_contracts.rs`, `tests/hito5_lists_adts_match.rs`, `tests/hito6_linearity_perceus_refinements.rs` y `tests/hito7_concurrency_channels.rs`):

```bash
cargo test
```

## Uso del CLI (Nokymac)

El compilador funciona como una herramienta de línea de comandos estándar.

Para validar estáticamente o ejecutar los demos incluidos:
```bash
cargo run -- check demo/hello_world.nk
cargo run -- run demo/loop_and_contracts.nk
cargo run -- run demo/result_and_lists.nk
cargo run -- run demo/linearity_and_refinements.nk
cargo run -- run demo/concurrent_pipeline.nk
```