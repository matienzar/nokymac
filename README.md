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

## Arquitectura del Compilador

El pipeline de `nokymac` está diseñado en fases estrictamente aisladas y modularizadas por responsabilidad:

* **Fase 1: Frontend (Completada ✅)**
  * Lexer determinista basado en autómatas finitos (`logos`) con soporte para `mut`, `while`, `break`, `continue`, `if`/`else if`/`else`, `%`, `struct`, `spawn`, `sync`, `requires`/`ensures`.
  * Parser Descendente Recursivo sin ambigüedades LL(1). Precedencia de operadores matemática.
  * Generación de Árbol Sintáctico Abstracto (AST) serializable a JSON.
* **Fase 2: Lowering (Completada ✅)**
  * Desugaring sintáctico (ej. aplanado de pipelines `a |> f(b)` a `f(a, b)`).
  * Transformación de AST a **Nokyma IR** (`IrStmt::While`, `IrStmt::Break`, `IrStmt::Continue`, `IrStmt::Assign`, `IrStmt::Assert`, `IrExpr::If`, `IrExpr::StructInit`).
  * Inyección recursiva de postcondiciones `ensures` sobre todos los `return` (incluyendo retornos tempranos y expresiones implícitas finales).
* **Fase 3: Optimizador Lineal (Completada ✅)**
  * Algoritmo **Perceus** operativo sobre Nokyma IR.
  * Análisis de *Live Variables* (Backward Analysis) con cálculo de **punto fijo para bucles `while`** (incluyendo `break`/`continue`) y evaluación inversa derecha-izquierda en expresiones compuestas.
  * Inserción automática de `Drop` (variables muertas) y transformación a `Move` (último uso/reúso in-place).
* **Fase 4: Type Checker & Concurrencia (`src/semantic/typecheck/`) (Completada ✅)**
  * Modularizado en `mod.rs` (programa/contratos), `stmt.rs` (bloques/mutabilidad/bucles), `expr.rs` (inferencia estricta de operadores y tipos) y `captures.rs` (Share-Nothing).
  * **Control de Inmutabilidad Estricta**: Bloqueo en tiempo de compilación de reasignaciones sobre variables o parámetros sin `mut`, validando además compatibilidad de tipos.
  * **Guardián Share-Nothing**: Análisis recursivo de capturas (incluyendo bloques `if` y `while`) que impide en tiempo de compilación pasar préstamos de memoria a fibras concurrentes (`spawn`).
  * **Validación Estática de Contratos**: Chequeo de tipos en `requires` y `ensures` (incluyendo el tipo de `result`) antes de llegar a la VM.
* **Fase 5: Backend de Ejecución (`src/runtime/vm/`) (Completada ✅)**
  * Modularizado en `mod.rs` (ejecución y `BlockFlow`), `ops.rs` (operadores sobre `Int`, `Float`, `String`, `Bool`) y `builtins.rs` (funciones nativas).
  * Ejecución real de las primitivas de Perceus (`Move` in-place, `Drop`).
  * **Control de flujo completo**: Ejecución de bucles `while`, `break`, `continue`, condicionales `if`/`else if`/`else` como expresiones y propagación de `return` temprano a través de bloques anidados.
  * **Design by Contract (Runtime):** Evaluación estricta de aserciones. Si un agente de IA inyecta datos inválidos, la VM aborta la ejecución antes de corromper el estado.
  * **Aislamiento de Entorno (Stack Frames):** Llamadas a funciones de usuario gestionadas mediante contextos aislados que impiden colisiones o sobreescritura de memoria local.

## Contratos Design-by-Contract (`requires` y `ensures`)

- **Precondiciones (`requires`):** Validadas estáticamente en `TypeChecker` (deben evaluar a `Bool` sobre los parámetros) e inyectadas como `IrStmt::Assert` al inicio de la función en `LoweringContext::lower_fn`.
- **Postcondiciones (`ensures`):** Validadas estáticamente en `TypeChecker` (ligando `result` al tipo de retorno) e inyectadas automáticamente antes de cualquier salida de la función (`return` explícito, temprano o expresión implícita final); si fallan, la VM aborta con `VIOLACIÓN DE CONTRATO`.

## Testing y Validación

Nokyma incluye baterías de tests de integración organizadas por hito (`tests/integration.rs` y `tests/hito4_core_and_contracts.rs`) que garantizan la estabilidad de toda la arquitectura:

```bash
cargo test
```

## Uso del CLI (Nokymac)

El compilador funciona como una herramienta de línea de comandos estándar.

Para validar estáticamente un archivo (Sintaxis, Type Checking, Share-Nothing y Perceus Liveness):
```bash
cargo run -- check demo/hello_world.nk
cargo run -- run demo/loop_and_contracts.nk
```