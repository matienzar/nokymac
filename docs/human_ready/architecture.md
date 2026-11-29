# Arquitectura del Compilador (`nokymac v1.0`)

`nokymac` es un compilador multi-pasada escrito en Rust, diseñado bajo el principio de **separación estricta de responsabilidades**: cada fase transforma una representación bien definida en la siguiente y los archivos se mantienen pequeños y modulares.

---

## 1. Pipeline Completo

```mermaid
flowchart TD
    SRC["Archivos fuente .nk<br/>(multi-archivo con import)"] --> LOADER["1. Module Loader<br/>src/frontend/loader.rs<br/>(grafos diamante + detección ciclos)"]
    LOADER --> LEX["2. Lexer (logos)<br/>src/frontend/lexer.rs"]
    LEX --> PARSER["3. Parser LL(1)<br/>src/frontend/parser/"]
    PARSER --> AST["AST Serializable<br/>src/frontend/ast.rs"]
    AST --> TC["4. Type Checker + Linealidad<br/>+ Exhaustividad + Share-Nothing<br/>src/semantic/typecheck/"]
    TC -- "Error" --> DIAG["Diagnósticos Humanos / --json<br/>src/diagnostics.rs"]
    TC -- "Válido ✅" --> LOWER["5. Lowering + Contratos<br/>src/ir/lower/"]
    LOWER --> IR["Nokyma IR<br/>src/ir/mod.rs"]
    IR --> PERCEUS["6. Optimizador Perceus<br/>src/ir/perceus.rs<br/>(Dup / Drop / Move)"]
    PERCEUS --> BCC["7a. Bytecode Compiler<br/>src/runtime/bytecode/compiler.rs"]
    BCC --> BCVM["8a. Bytecode VM v1.0 (por defecto)<br/>src/runtime/bytecode/vm.rs"]
    BCC --> DISASM["Desensamblador (disasm)<br/>src/runtime/bytecode/opcodes.rs"]
    PERCEUS --> IRVM["8b. VM IR de Referencia (--ir)<br/>src/runtime/vm/"]
```

---

## 2. Mapa Modular del Código Fuente (`src/`)

### Frontend (`src/frontend/`)
| Módulo | Responsabilidad |
| :--- | :--- |
| `loader.rs` | Resuelve `import "ruta.nk"` relativos, deduplica grafos en diamante y aborta ante ciclos de importación. |
| `lexer.rs` | Tokenizador determinista sobre `logos` con rangos de bytes (`Span`) exactos. |
| `ast.rs` | Estructuras del AST (`Program`, `TopLevelDecl`, `Stmt`, `Expr`, `TypeExpr`, `Pattern`) serializables con `serde`. |
| `parser/mod.rs` | Coordinación del parser descendente recursivo LL(1) y recuperación de `Span`. |
| `parser/decl.rs` | Parseo de `import`, `fn` (con contratos), `task`, `struct`, `type` (sumas y refinados `where`). |
| `parser/stmt.rs` | Parseo de `let`/`let mut`, asignaciones, `while`, `break`, `continue`, `return`, `spawn`, `sync`. |
| `parser/expr.rs` | Precedencia de operadores, pipelines `|>`, `if`/`else if`/`else`, `match`, listas `[...]`, indexación y rutas `::`. |

### Análisis Semántico (`src/semantic/typecheck/`)
| Módulo | Responsabilidad |
| :--- | :--- |
| `mod.rs` | Registro de firmas (`fn`, `task`, `struct`, enums, tipos refinados), tabla base de stdlib y validación de contratos (`requires`/`ensures`/`where`). |
| `stmt.rs` | Validación de bloques, inmutabilidad estricta (`mut`), profundidad de bucle (`break`/`continue`) y flujos divergentes. |
| `expr.rs` | Inferencia y verificación estricta de expresiones, operadores, `List[T]`, `Channel[T]`, `if/else` y llamadas stdlib. |
| `linearity.rs` | Rastreo de propiedad lineal (`unique`/`borrow`): detección estática de *use-after-move*, bloqueo `borrow → unique` y consumo en `while`. |
| `match_check.rs` | Tipado de patrones y verificación estática de exhaustividad sobre ADTs, `Bool` y comodín `_`. |
| `captures.rs` | Análisis Share-Nothing: impide capturar o transferir referencias `borrow` a `spawn` o `send`. |

### Representación Intermedia y Perceus (`src/ir/`)
| Módulo | Responsabilidad |
| :--- | :--- |
| `mod.rs` | Definición de `IrModule`, `IrFunction`, `IrStmt` (incluyendo `Dup`/`Drop`/`Assert`/`Spawn`/`Sync`) e `IrExpr` (`Move`, etc.). |
| `lower/mod.rs` | Traducción AST → IR, desugaring de pipelines `|>` y `list.push(...)`. |
| `lower/contracts.rs` | Inyección recursiva de postcondiciones `ensures` en todos los puntos de retorno y sustitución de `value` para tipos refinados (`where`). |
| `perceus.rs` | Análisis de *liveness* inverso con punto fijo en `while`, evaluación derecha-izquierda, aislamiento de patrones `match`, emisión de `Dup`/`Drop`/`Move` y rollback automático en ramas `if`. |

### Backends de Ejecución y Runtime Compartido (`src/runtime/`)
| Módulo | Responsabilidad |
| :--- | :--- |
| `bytecode/opcodes.rs` | ISA de pila (`OpCode`), `CompiledModule`/`CompiledFunction` y desensamblador determinista `disassemble`. |
| `bytecode/compiler.rs` | Compilación de IR post-Perceus a bytecode plano con parcheo de saltos y desenrollado seguro de ámbitos `match`/`sync`. |
| `bytecode/vm.rs` | **Bytecode VM v1.0**: bucle plano `while ip < code.len()`, pilas aisladas por frame, `MemoryStats` y ejecución concurrente en hilos OS. |
| `vm/mod.rs` | **VM IR de referencia (`--ir`)**, enum `Value` (`Send + 'static`) y métricas `MemoryStats`. |
| `vm/concurrency.rs` | `ChannelHandle` thread-safe (`mpsc` + `Arc<Mutex>`), captura de entorno para `spawn` y barrera estructurada `join_all`. |
| `vm/ops.rs`, `vm/builtins.rs`, `vm/match_eval.rs` | Primitivas compartidas sin duplicación entre la Bytecode VM y la VM IR de referencia. |

### Diagnósticos y CLI (`src/`)
| Módulo | Responsabilidad |
| :--- | :--- |
| `diagnostics.rs` | Conversión `Span → (línea, columna, snippet)`, formato humano y serialización JSON determinista sin dependencias extra. |
| `main.rs` | Interfaz CLI: `check [--json]`, `run [--ir]` y `disasm`. |

---

## 3. Preparado para `v2.0` (Backend Nativo)

El diseño desacoplado de **`Nokyma IR` post-Perceus** garantiza que el futuro backend nativo (Cranelift o codegen Rust/C) podrá consumir exactamente el mismo `IrModule` con las instrucciones `Dup`, `Drop`, `Move` y `Assert` ya resueltas, sin modificar el Frontend, el Type Checker ni el Optimizador Perceus.
