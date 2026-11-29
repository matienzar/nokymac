# Nokyma (`nokymac`) — El Lenguaje de Sistemas y Plataforma **AI-First**

> **Cero magia. Cero Garbage Collector. Cero lifetimes. Contratos ejecutables y diagnósticos máquina-legibles desde el compilador.**

**Nokyma** (`.nk`) es un lenguaje de programación de sistemas y su compilador de referencia escrito en Rust (**`nokymac v1.0` operativo**), diseñado desde cero para resolver una brecha real de nuestra época: **los lenguajes y frameworks actuales se diseñaron hace décadas solo para humanos, y hoy frenan tanto a los equipos de ingeniería como a los agentes de IA.**

---

## 🎯 ¿Por qué existe Nokyma? (El Problema)

Cuando un desarrollador humano o un agente de IA trabaja en un stack tradicional (ORMs mágicos, contenedores de inyección de dependencias reflexivos, middlewares ocultos, concurrencia con memoria compartida o sistemas de lifetimes complejos), ocurren tres problemas graves:

1. **Fragmentación de contexto:** Entender un simple caso de uso obliga a saltar entre 8 o 12 archivos entre controladores, decoradores, repositorios, interceptores y configuración implícita. Las IAs desperdician ventana de contexto y cometen alucinaciones semánticas.
2. **Seguridad cara o impredecible:** O se paga el coste de latencia/memoria de un Garbage Collector, o se paga la fricción cognitiva de anotaciones de *lifetimes* manuales donde tanto humanos como LLMs se atascan en ciclos interminables de errores del *borrow checker*.
3. **Feedback poco estructurado:** Los compiladores rara vez ofrecen contratos de dominio ejecutables de primera clase ni salidas deterministas optimizadas para bucles autónomos de verificación y autocorrección.

### La Propuesta de Nokyma: Velocidad para Humanos **y** Superpoderes para Agentes IA

| Dimensión | Stacks Tradicionales | **Nokyma (`nokymac`)** |
| :--- | :--- | :--- |
| **Arquitectura** | Capas horizontales, DI reflexiva, magia implícita | **Vertical Scaffolding**: flujos explícitos de arriba a abajo, cero estado oculto |
| **Memoria** | Garbage Collector (pausas) o Lifetimes manuales | **Perceus determinista** (`Dup` / `Drop` / `Move` in-place) + propiedad lineal (`unique` / `borrow`) |
| **Concurrencia** | Memoria compartida + `Mutex` + *data races* | **Share-Nothing estricto**: `task`, `spawn`, barrera estructurada `sync` y `Channel[T]` |
| **Reglas de negocio** | Dispersas en validadores externos y tests manuales | **Design by Contract nativo**: `requires`, `ensures` y tipos refinados (`where value > 0`) |
| **Experiencia IA** | Errores en texto libre, sintaxis ambigua | **Diagnósticos `--json`**, gramática LL(1) limpia y documentación **AI-Ready** dedicada |

> **¿Por qué esto acelera exponencialmente a las propias IAs?**
> Un agente IA que escribe o mantiene código en Nokyma no tiene que "adivinar" qué hace un middleware oculto ni pelearse con anotaciones de vida útil. Todo el flujo está a la vista, las invariantes de negocio están incrustadas en el tipo (`type Precio = Float where value > 0.0`), y un solo comando (`nokymac check --json`) devuelve exactamente qué falló, en qué fase, archivo, línea y columna para autocorregirse en una sola iteración.

---

## ✨ Un vistazo a Nokyma (Ejecutable hoy en `v1.0`)

```nokyma
type EscalaPositiva = Int where value > 0
type ReporteLote = Exito(Int) | Vacio

task procesar_lote(canal: Channel[ReporteLote], unique escala: EscalaPositiva, base: Int) {
    if base == 0 {
        send(canal, ReporteLote::Vacio)
    } else {
        send(canal, ReporteLote::Exito(base * escala))
    }
}

fn main() -> String {
    let canal: Channel[ReporteLote] = channel()
    let e1: unique EscalaPositiva = 3

    sync {
        spawn procesar_lote(canal, e1, 20) // `e1` se mueve de forma segura al hilo (Share-Nothing)
    }

    let reporte = recv(canal)
    let texto = match reporte {
        ReporteLote::Exito(p) => "Puntos=" + to_string(p),
        ReporteLote::Vacio => "Sin datos",
    }
    print(texto)
    return texto
}
```

---

## 🗺️ Plan Estratégico (Corto, Medio y Largo Plazo)

Nokyma sigue una hoja de ruta pragmática y verificable por hitos. Cada fase entrega software real que compila y pasa tests antes de abrir la siguiente:

```mermaid
flowchart LR
    F1["Fase 1 ✅ COMPLETADA<br/>Compilador nokymac v1.0<br/>(Perceus, Linealidad, Contratos,<br/>Share-Nothing, Módulos, Bytecode VM)"] --> F2["Fase 2 🚧 SIGUIENTE<br/>Framework AI-Ready Vertical<br/>(Host/FFI HTTP, JSON, SQL,<br/>Transacciones lineales con Rollback)"]
    F2 --> F3["Fase 3 🔭 LARGO PLAZO<br/>Ecosistema y Nativo v2.0<br/>(Backend Cranelift/Nativo,<br/>Servidor LSP + MCP para IAs,<br/>Paquetes deterministas)"]
```

- **Corto plazo (Completado ✅ — `nokymac v1.0`):** Compilador multi-pasada en Rust con 63 tests de integración, sistema de tipos estricto, inmutabilidad por defecto (`mut`), listas/ADTs/`match` exhaustivo, linealidad `unique`/`borrow`, Perceus (`Dup`/`Drop`/`Move`), concurrencia real en hilos OS (`task`/`Channel[T]`/`spawn`/`sync`), módulos (`import`), stdlib mínima, diagnósticos `--json` y **Bytecode VM de pila** con desensamblador (`disasm`).
- **Medio plazo (Próximo paso — Framework AI-Ready):** Construir sobre `nokymac v1.0` el primer framework backend **Share-Nothing y Cero Magia** (inspirado en [`demo/pet_shop/create_pet.nk`](demo/pet_shop/create_pet.nk)): capa host/FFI extensible para HTTP, JSON y SQL, transacciones de base de datos modeladas como tipos lineales (`Drop` = `ROLLBACK` automático), y derivación de contratos de API desde los propios tipos refinados.
- **Largo plazo (Ecosistema & `v2.0`):** Compilación a código máquina nativo (Cranelift / codegen sobre el mismo `Nokyma IR`), servidor **LSP + MCP nativo** para que cualquier IDE o agente autónomo consulte tipos, contratos e IR en tiempo real, y benchmarks reproducibles de productividad humano+IA y rendimiento.

👉 Consulta el detalle completo en [**Plan Estratégico y Guía de Contribución**](docs/human_ready/roadmap_and_contributing.md).

---

## 📚 Documentación Dual: Human-Ready & AI-Ready

Nokyma mantiene dos pistas documentales sincronizadas porque **humanos y LLMs leen y aprenden de forma distinta**:

### 👤 Para Humanos ([`docs/human_ready/`](docs/human_ready/))
Diseñada para comprender el *porqué*, la arquitectura interna y aprender el lenguaje paso a paso:
- [**Filosofía AI-First**](docs/human_ready/philosophy.md) — El manifiesto técnico: por qué abandonar la magia implícita y los lifetimes manuales.
- [**Tutorial Rápido (Quickstart)**](docs/human_ready/tutorial.md) — De cero a concurrencia Share-Nothing, contratos y módulos en minutos.
- [**Manual de Referencia del Lenguaje (LRM)**](docs/human_ready/language_reference.md) — Especificación completa de tipos, operadores, `match`, linealidad, concurrencia, módulos y stdlib.
- [**Arquitectura del Compilador**](docs/human_ready/architecture.md) — Pipeline completo, diagramas y mapa modular de `src/`.
- [**Plan Estratégico y Cómo Colaborar**](docs/human_ready/roadmap_and_contributing.md) — Hoja de ruta a medio/largo plazo, casos de uso objetivo y guía para colaboradores.

### 🤖 Para Agentes de IA y LLMs ([`docs/ai_ready/`](docs/ai_ready/))
Diseñada para máxima densidad semántica, cero ruido y mínima carga de tokens. Si vas a usar un agente IA para programar en Nokyma o contribuir a `nokymac`, dale estos archivos como contexto:
- [**Índice de Entrada para Agentes (`docs/ai_ready/README.md`)**](docs/ai_ready/README.md) — Mapa rápido estilo `llms.txt` y protocolo de trabajo.
- [**System Prompt y Directivas v1.0**](docs/ai_ready/system_prompt.md) — Reglas exactas de generación, errores típicos a evitar y checklist de código válido.
- [**Gramática Formal EBNF**](docs/ai_ready/grammar.ebnf) — Producción 1:1 con el parser LL(1) actual.
- [**Reglas de Memoria Perceus y Concurrencia**](docs/ai_ready/memory_rules.md) — Invariantes formales de `Dup`/`Drop`/`Move`, `unique`/`borrow` y `spawn`/`sync`.
- [**Contrato CLI y Diagnósticos JSON**](docs/ai_ready/diagnostics_and_cli.md) — Esquema JSON exacto de `nokymac check --json` y bucle de autocorrección autónoma.

---

## 🚀 Inicio Rápido (en 60 segundos)

**Requisito:** Rust (`cargo`) instalado.

```bash
# 1. Ejecutar toda la batería de validación (63 tests de integración)
cargo test

# 2. Validación estática (formato humano o JSON AI-Ready)
cargo run -- check demo/modular_app/main.nk
cargo run -- check --json demo/modular_app/main.nk

# 3. Ejecutar en la Bytecode VM v1.0 (motor por defecto)
cargo run -- run demo/modular_app/main.nk

# 4. Ejecutar en la VM IR de referencia (con traza explícita de Perceus y contratos)
cargo run -- run --ir demo/modular_app/main.nk

# 5. Inspeccionar el bytecode compilado (PERCEUS_DUP/DROP, MOVE_VAR, ASSERT, SPAWN, SYNC)
cargo run -- disasm demo/modular_app/main.nk
```

### Demos Ejecutables Incluidos (`demo/`)

| Demo | Qué demuestra | Comando |
| :--- | :--- | :--- |
| [`hello_world.nk`](demo/hello_world.nk) | Pipelines `\|>`, `requires`/`ensures`, `unique`, `spawn`/`sync` | `cargo run -- run demo/hello_world.nk` |
| [`loop_and_contracts.nk`](demo/loop_and_contracts.nk) | `while`, `break`/`continue`, `else if`, `Float`/`String`, `struct` | `cargo run -- run demo/loop_and_contracts.nk` |
| [`result_and_lists.nk`](demo/result_and_lists.nk) | `List[T]` mutable/inmutable, Tipos Suma (ADTs) y `match` exhaustivo | `cargo run -- run demo/result_and_lists.nk` |
| [`linearity_and_refinements.nk`](demo/linearity_and_refinements.nk) | Tipos refinados (`where value > 0`), `unique` vs `borrow`, Perceus | `cargo run -- run demo/linearity_and_refinements.nk` |
| [`concurrent_pipeline.nk`](demo/concurrent_pipeline.nk) | `task`, `Channel[T]`, hilos OS paralelos y barrera estructurada `sync` | `cargo run -- run demo/concurrent_pipeline.nk` |
| [`modular_app/main.nk`](demo/modular_app/main.nk) | Multi-archivo (`import`), stdlib (`print`/`to_string`/`to_float`) y Bytecode VM | `cargo run -- run demo/modular_app/main.nk` |
| [`pet_shop/create_pet.nk`](demo/pet_shop/create_pet.nk) | *Diseño conceptual (Fase 2)*: caso de uso backend vertical del futuro framework | Referencia estratégica |

---

## 🤝 Buscamos Apoyos y Colaboradores

Nokyma es un proyecto abierto, ambicioso y pragmático. **No es un juguete teórico**: el compilador v1.0 ya compila, verifica memoria lineal, ejecuta hilos reales y corre sobre su propia Bytecode VM con 0 dependencias pesadas.

Si te apasiona reimaginar cómo desarrollaremos software en la era de la IA, nos encantaría contar contigo en cualquiera de estas áreas:

- **Ingeniería de Compiladores (Rust):** optimizaciones de IR/Bytecode, mejora de diagnósticos multi-archivo y futuro backend nativo (Cranelift/LLVM).
- **Diseño del Framework AI-Ready (Fase 2):** capa host/FFI para HTTP, JSON, PostgreSQL/SQLite y recursos lineales (transacciones con rollback automático).
- **Tooling para Agentes IA:** servidor LSP, integración **MCP (Model Context Protocol)** y benchmarks de generación de código con distintos LLMs.
- **Documentación, Ejemplos y Comunidad:** casos de uso reales, tutoriales y difusión del proyecto.

Lee [**Plan Estratégico y Guía de Contribución**](docs/human_ready/roadmap_and_contributing.md) para ver nuestros principios no negociables y cómo empezar con tu primera aportación (o apunta a tu agente IA hacia [`docs/ai_ready/README.md`](docs/ai_ready/README.md)).