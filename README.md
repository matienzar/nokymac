# Nokyma (Nokymac Compiler)

Nokyma (`.nk`) es un lenguaje de programación de sistemas diseñado desde cero con una filosofía **AI-First**. Prioriza la claridad radical, la seguridad por defecto y el rendimiento sin fricción, eliminando la ambigüedad sintáctica para que tanto humanos como agentes de IA (LLMs) puedan generar, analizar y refactorizar código de forma determinista.

El compilador de referencia, `nokymac`, está escrito en Rust.

## Filosofía Core

1. **AI-First (Cero Magia):** Sin ORMs ocultos, sin middlewares opacos, sin inyección de dependencias reflexiva. Todo el contexto es explícito.
2. **Memoria Perceus (Cero GC, Cero Lifetimes):** Gestión de memoria determinista en tiempo de compilación. El compilador analiza el flujo inverso (*liveness*) e inyecta operaciones de incremento (`Dup`), destrucción (`Drop`) y consumo destructivo (`Move`) automáticamente.
3. **Concurrencia Share-Nothing:** Memoria aislada por fibra. Paso de mensajes mediante movimiento de propiedad (`unique`).
4. **Contratos Estáticos:** Tipos refinados y cláusulas `requires`/`ensures` para validación formal del comportamiento.

## Arquitectura del Compilador

El pipeline de `nokymac` está diseñado en fases estrictamente aisladas:

* **Fase 1: Frontend (Completada ✅)**
  * Lexer determinista basado en autómatas finitos (`logos`).
  * Parser Descendente Recursivo sin ambigüedades LL(1). Precedencia de operadores matemática.
  * Generación de Árbol Sintáctico Abstracto (AST) serializable a JSON.
* **Fase 2: Lowering (Completada ✅)**
  * Desugaring sintáctico (ej. aplanado de pipelines `a |> f(b)` a `f(a, b)`).
  * Transformación de AST a **Nokyma IR** (Representación Intermedia plana).
* **Fase 3: Optimizador Lineal (Completada ✅)**
  * Algoritmo **Perceus** operativo sobre Nokyma IR.
  * Análisis de *Live Variables* (Backward Analysis).
  * Inserción automática de `Drop` (variables muertas) y transformación a `Move` (último uso/reúso in-place).
* **Fase 4: Type Checker & Concurrencia (Completada ✅)**
  * Validación de firmas de funciones y propagación de tipos.
  * Preservación del calificador lineal (`unique`, `borrow`) en la tabla de símbolos.
  * **Guardián Share-Nothing**: Análisis recursivo de capturas (`Capture Analysis`) que impide en tiempo de compilación pasar préstamos de memoria a fibras concurrentes (`spawn`).
* **Fase 5: Backend de Ejecución (Nokyma VM) (Completada ✅)**
  * Máquina virtual de pila en Rust para evaluar Nokyma IR.
  * Ejecución real de las primitivas de Perceus (`Move` in-place, `Drop` de liberación de memoria real).
  * Soporte de Built-ins y funciones nativas simuladas (ej. Tensores).

## Estructura del Proyecto

```text
nokymac/
├── src/
│   ├── lexer.rs     # Tokenización determinista
│   ├── ast.rs       # Estructuras del Árbol Sintáctico Abstracto
│   ├── parser.rs    # Análisis gramatical y resolución de precedencia
│   ├── ir.rs        # Nokyma Intermediate Representation (IR)
│   ├── lower.rs     # Traductor AST -> IR
│   ├── perceus.rs   # Algoritmo de gestión de memoria estática
│   └── main.rs      # CLI y orquestador del pipeline
├── Cargo.toml
└── README.md