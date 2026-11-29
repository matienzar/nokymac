# Filosofía de Nokyma (AI-First & Vertical Scaffolding)

Bienvenido a Nokyma. Si alguna vez has sentido que los frameworks modernos te obligan a navegar por una selva de *abstract factories*, ORMs mágicos, contenedores de inyección de dependencias y middlewares opacos solo para insertar un registro en una base de datos, estás en el lugar correcto.

---

## 1. El Problema Real: El Impuesto de la Magia en la Era de la IA

Las arquitecturas dominantes de los últimos 20 años (capas horizontales rígidas, DI por reflexión, anotaciones mágicas, metaprogramación implícita) nacieron para ocultar *boilerplate* en lenguajes verbosos. Sin embargo, hoy tienen un coste altísimo para **dos audiencias a la vez**:

1. **Para desarrolladores humanos:** El flujo real de una petición está fragmentado en 10 archivos distintos. Un error en producción depende de un interceptor global, un *lazy load* oculto del ORM o un *race condition* sobre estado compartido.
2. **Para agentes de IA (LLMs):** Los modelos de lenguaje razonan sobre la ventana de contexto que tienen delante. Cuando el comportamiento real depende de convenciones invisibles, reflexión en tiempo de ejecución o reglas dispersas en docenas de ficheros, el agente consume miles de tokens rastreando contexto y aumenta drásticamente su tasa de alucinaciones.

En resumen: **la "magia" que antes parecía conveniencia ahora es ruido estructural.**

---

## 2. Los 5 Pilares No Negociables de Nokyma

### I. Vertical Scaffolding (Código que se lee como un libro)
Cada caso de uso debe ser un flujo vertical explícito, de arriba abajo:
1. Llegan datos validados por tipos y contratos.
2. Las dependencias (conexiones, canales, recursos) entran explícitamente como parámetros.
3. Las transformaciones fluyen en línea recta (`|>`), sin efectos secundarios ocultos.
4. Sale un resultado tipado explícitamente (ADTs como `Ok` / `Err`, cero excepciones sorpresa).

### II. Memoria Determinista Perceus (Sin GC y sin Lifetimes Manuales)
La industria suele obligarte a elegir entre dos extremos:
- **Garbage Collector:** fácil de escribir, pero con pausas de latencia y mayor consumo de RAM.
- **Borrow Checker con Lifetimes explícitos:** rendimiento extremo, pero con una curva cognitiva donde tanto humanos como LLMs se bloquean en peleas de anotaciones `'a`, `'b`.

Nokyma adopta el enfoque **Perceus**: el compilador ejecuta análisis de flujo inverso (*backward liveness*) sobre la representación intermedia e inyecta automáticamente:
- `Move` destructivo en el último uso de un valor (reutilización *in-place*).
- `Dup` en lecturas compartidas previas.
- `Drop` determinista en cuanto un recurso deja de estar vivo — incluyendo rutas de salida temprana (`return`), lo que permite patrones como **rollback automático de transacciones** si una función sale antes de hacer `commit`.

### III. Concurrencia Share-Nothing Real
La memoria compartida mutable es la raíz de los bugs más difíciles de reproducir. En Nokyma:
- Las unidades concurrentes (`task`) **no pueden recibir referencias `borrow`**; el compilador lo prohíbe estáticamente.
- Para enviar datos a otro hilo (`spawn` o `send`), debes **transferir propiedad (`unique`)** o enviar valores aislados a través de canales tipados `Channel[T]`.
- Todo bloque `sync { ... }` impone **concurrencia estructurada**: ningún hilo hijo queda huérfano y cualquier fallo se propaga de forma determinista.

### IV. Contratos de Dominio en el Lenguaje (Design by Contract)
Las reglas de negocio no deberían vivir solo en comentarios o en tests externos que pueden quedarse desactualizados. En Nokyma las invariantes forman parte del código:
- **Tipos refinados:** `type PositiveInt = Int where value > 0`
- **Precondiciones:** `requires cantidad > 0`
- **Postcondiciones:** `ensures result >= 0`

El compilador valida estáticamente sus tipos y la VM garantiza su cumplimiento en todas las rutas de ejecución. Si una IA genera una implementación que viola el contrato, el fallo es inmediato, localizado y explícito.

### V. Simbiosis Humano + IA + Compilador
Nokyma no pretende reemplazar al ingeniero ni tratar a la IA como un mero autocompletado. Busca un **bucle de retroalimentación de alta velocidad**:

```mermaid
flowchart LR
    H["Humano / Arquitecto<br/>Define contratos, tipos refinados<br/>y arquitectura vertical"] --> AI["Agente IA<br/>Lee docs/ai_ready/ y genera<br/>implementación determinista"]
    AI --> C["nokymac check --json<br/>Valida tipos, linealidad,<br/>Share-Nothing y exhaustividad"]
    C -- "Error estructurado<br/>(fase, archivo, línea, col)" --> AI
    C -- "OK ✅" --> VM["Bytecode VM v1.0<br/>Ejecuta contratos y concurrencia<br/>con memoria Perceus"]
```

Cuanto más claro, explícito y estricto es el compilador, **más rápido y fiable avanza el agente IA**, y menos tiempo invierte el humano revisando bugs evitables.
