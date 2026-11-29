# Nokyma (Nokymac Compiler)

Nokyma (`.nk`) es un lenguaje de programación de sistemas diseñado desde cero con una filosofía **AI-First**. Prioriza la claridad radical, la seguridad por defecto y el rendimiento sin fricción, eliminando la ambigüedad sintáctica para que tanto humanos como agentes de IA (LLMs) puedan generar, analizar y refactorizar código de forma determinista.

El compilador de referencia, `nokymac`, está escrito en Rust.

## Filosofía Core

1. **AI-First (Cero Magia):** Sin ORMs ocultos, sin middlewares opacos, sin inyección de dependencias reflexiva. Todo el contexto es explícito.
2. **Memoria Perceus (Cero GC, Cero Lifetimes):** Gestión de memoria determinista en tiempo de compilación. El compilador analiza el flujo inverso (*liveness*) e inyecta operaciones de incremento (`Dup`), destrucción (`Drop`) y consumo destructivo (`Move`) automáticamente.
3. **Concurrencia Share-Nothing:** Memoria aislada por fibra. Paso de mensajes mediante movimiento de propiedad (`unique`).
4. **Contratos Estáticos:** Tipos refinados y cláusulas `requires`/`ensures` para validación formal del comportamiento.
5. **Expresiones basadas en bloques:** Las sentencias de control como `if`/`else` actúan como expresiones funcionales y retornan automáticamente el valor de su última instrucción sin necesidad de usar `return`.
6. **Expresividad Matemática Constricta:** Soporte completo de operadores aritméticos (`+`, `-`, `*`, `/`, `%`), unarios (`not`, `-`) y lógicos (`and`, `or`, `>`, `<`, `>=`, `<=`, `==`, `!=`) evaluados estrictamente en tiempo de compilación y runtime.
7. **Inmutabilidad Estricta por Defecto (`mut`):** Todas las variables y parámetros son inmutables por defecto (`let`). Cualquier reasignación exige declarar mutabilidad explícita (`let mut`); de lo contrario, el compilador aborta en análisis semántico.
8. **Control de Flujo Iterativo (`while`):** Bucles controlados por condición booleana estricta con análisis de liveness de punto fijo en Perceus y propagación segura de retornos tempranos en la VM.

## Arquitectura del Compilador

El pipeline de `nokymac` está diseñado en fases estrictamente aisladas:

* **Fase 1: Frontend (Completada ✅)**
  * Lexer determinista basado en autómatas finitos (`logos`) con soporte para `mut`, `while`, `if`/`else`, `struct`, `spawn`, `sync`, `requires`/`ensures`.
  * Parser Descendente Recursivo sin ambigüedades LL(1). Precedencia de operadores matemática.
  * Generación de Árbol Sintáctico Abstracto (AST) serializable a JSON.
* **Fase 2: Lowering (Completada ✅)**
  * Desugaring sintáctico (ej. aplanado de pipelines `a |> f(b)` a `f(a, b)`).
  * Transformación de AST a **Nokyma IR** (Representación Intermedia plana con `IrStmt::While`, `IrStmt::Assign`, `IrStmt::Assert`, `IrExpr::If`, `IrExpr::StructInit`).
* **Fase 3: Optimizador Lineal (Completada ✅)**
  * Algoritmo **Perceus** operativo sobre Nokyma IR.
  * Análisis de *Live Variables* (Backward Analysis) con cálculo de **punto fijo para bucles `while`** y evaluación inversa derecha-izquierda en expresiones compuestas.
  * Inserción automática de `Drop` (variables muertas) y transformación a `Move` (último uso/reúso in-place).
* **Fase 4: Type Checker & Concurrencia (Completada ✅)**
  * Validación de firmas de funciones, propagación de tipos y validación de condiciones booleanas (`if`/`while`).
  * **Control de Inmutabilidad Estricta**: Bloqueo en tiempo de compilación de reasignaciones sobre variables o parámetros sin `mut`, validando además compatibilidad de tipos.
  * Preservación del calificador lineal (`unique`, `borrow`) en la tabla de símbolos.
  * **Guardián Share-Nothing**: Análisis recursivo de capturas (incluyendo bloques `if` y `while`) que impide en tiempo de compilación pasar préstamos de memoria a fibras concurrentes (`spawn`).
  * **Contratos Estáticos**: Traducción algorítmica de precondiciones (`requires`) y postcondiciones (`ensures`) a instrucciones `Assert` en el IR.
* **Fase 5: Backend de Ejecución (Nokyma VM) (Completada ✅)**
  * Máquina virtual en Rust para evaluar Nokyma IR POST-PERCEUS.
  * Ejecución real de las primitivas de Perceus (`Move` in-place, `Drop`).
  * **Control de flujo completo**: Ejecución de bucles `while`, condicionales `if`/`else` como expresiones y propagación de `return` temprano a través de bloques anidados.
  * **Design by Contract (Runtime):** Evaluación estricta de aserciones. Si un agente de IA inyecta datos inválidos, la VM aborta la ejecución antes de corromper el estado.
  * Soporte de Built-ins y funciones nativas simuladas (ej. Tensores).
  * **Aislamiento de Entorno (Stack Frames):** Llamadas a funciones de usuario gestionadas mediante clonación y sustitución de contextos (*environments*) que impiden colisiones o sobreescritura de memoria local.

## Contratos Design-by-Contract (`requires` y `ensures`)

- **Precondiciones (`requires`):** Se inyectan como `IrStmt::Assert` al inicio del cuerpo de la función en `LoweringContext::lower_fn` y se evalúan en `VirtualMachine` antes de ejecutar el cuerpo.
- **Postcondiciones (`ensures`):** Se ligan a `result` antes del retorno de la función y se validan mediante `IrStmt::Assert` antes de devolver el valor final; si fallan, la VM aborta con `VIOLACIÓN DE CONTRATO`.

## Testing y Validación

Nokyma incluye una batería de tests de integración automatizada (`tests/integration.rs`) que garantiza la estabilidad de la arquitectura aislando la compilación y ejecución de cada caso.

Para ejecutar la suite completa de pruebas arquitectónicas (Camino feliz matemático, bloqueos Share-Nothing y pánicos de Design by Contract):

```bash
cargo test
```

## Uso del CLI (Nokymac)

El compilador funciona como una herramienta de línea de comandos estándar.

Para validar estáticamente un archivo (Sintaxis, Type Checking, Share-Nothing y Perceus Liveness):
```bash
cargo run -- check script.nk