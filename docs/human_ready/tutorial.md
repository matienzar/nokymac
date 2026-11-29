# Tutorial Rápido de Nokyma (`nokymac v1.0`)

Esta guía te lleva desde tu primer programa hasta concurrencia Share-Nothing, contratos ejecutables, módulos multi-archivo e inspección de bytecode en menos de 10 minutos. Todos los ejemplos son 100% válidos y ejecutables hoy con `nokymac v1.0`.

> **Regla de oro sintáctica:** En Nokyma **no existen puntos y coma (`;`)**. Las sentencias se separan por saltos de línea y las variables son inmutables por defecto (`let`), salvo mutabilidad explícita (`let mut`).

---

## 1. Tu Primer Programa con Contratos y Stdlib

Crea un archivo `saludo.nk`:

```nokyma
type EdadValida = Int where value >= 0 and value <= 150

fn clasificar_edad(edad: EdadValida) -> String
    ensures result.length > 0
{
    if edad < 18 {
        return "Menor (" + to_string(edad) + ")"
    } else if edad < 65 {
        return "Adulto (" + to_string(edad) + ")"
    } else {
        return "Senior (" + to_string(edad) + ")"
    }
}

fn main() -> String {
    let edad: EdadValida = 32
    let etiqueta = clasificar_edad(edad)
    print("Resultado: " + etiqueta)
    return etiqueta
}
```

Valida y ejecuta:

```bash
# Validación estática legible para humanos
cargo run -- check saludo.nk

# Validación estática en formato JSON (ideal para agentes IA / CI)
cargo run -- check --json saludo.nk

# Ejecución en la Bytecode VM v1.0
cargo run -- run saludo.nk
```

---

## 2. Bucles (`while`), Mutabilidad (`let mut`) y Listas (`List[T]`)

Las listas son homogéneas y solo admiten `.push(...)` si la variable se declaró con `let mut`:

```nokyma
fn sumar_pares(limite: Int) -> Int
    requires limite >= 0
    ensures result >= 0
{
    let mut pares: List[Int] = []
    let mut i = 0

    while i <= limite {
        if i % 2 == 0 {
            pares.push(i)
        }
        i = i + 1
    }

    let mut suma = 0
    let mut j = 0
    while j < pares.length {
        suma = suma + pares[j]
        j = j + 1
    }
    return suma
}
```

Prueba también el demo completo de listas, tipos suma y `match` exhaustivo:
```bash
cargo run -- run demo/result_and_lists.nk
```

---

## 3. Manejo de Errores sin Excepciones: Tipos Suma (ADTs) y `match`

Nokyma no tiene excepciones ocultas. Los resultados falibles se modelan explícitamente con tipos suma y `match` **verificado estáticamente para exhaustividad**:

```nokyma
type Resultado = Ok(Int) | Err(String)

fn dividir(a: Int, b: Int) -> Resultado {
    if b == 0 {
        return Resultado::Err("división por cero")
    }
    return Resultado::Ok(a / b)
}

fn main() -> Int {
    let r = dividir(100, 4)
    return match r {
        Resultado::Ok(v) => v,
        Resultado::Err(_) => 0,
    }
}
```
Si olvidas cubrir la variante `Resultado::Err`, `nokymac check` abortará la compilación indicando exactamente la variante faltante.

---

## 4. Concurrencia Share-Nothing Real (`task`, `Channel[T]`, `spawn`, `sync`)

Las tareas concurrentes se declaran con `task` (el compilador prohíbe parámetros `borrow` para garantizar aislamiento total) y se comunican únicamente por canales tipados `Channel[T]`:

```nokyma
task trabajador(id: Int, salida: Channel[Int]) {
    send(salida, (id + 1) * 10)
}

fn main() -> Int {
    let ch: Channel[Int] = channel()

    // Barrera estructurada: espera a todos los hilos y propaga cualquier error
    sync {
        spawn trabajador(0, ch)
        spawn trabajador(1, ch)
        spawn trabajador(2, ch)
    }

    return recv(ch) + recv(ch) + recv(ch)
}
```

Ejecuta el demo concurrente real:
```bash
cargo run -- run demo/concurrent_pipeline.nk
```

---

## 5. Proyectos Multi-Archivo (`import`) e Inspección de Bytecode (`disasm`)

Divide tu código en archivos con `import "ruta_relativa.nk"`. Revisa el ejemplo multi-archivo en [`demo/modular_app/`](../../demo/modular_app/main.nk):

```bash
# Ejecutar en la Bytecode VM (por defecto)
cargo run -- run demo/modular_app/main.nk

# Comparar con la VM IR de referencia (muestra trazas Perceus y contratos)
cargo run -- run --ir demo/modular_app/main.nk

# Ver el bytecode plano generado (PERCEUS_DUP/DROP, MOVE_VAR, ASSERT, SPAWN, SYNC)
cargo run -- disasm demo/modular_app/main.nk
```

---

## Siguientes Pasos
- Profundiza en cada regla del lenguaje en el [**Manual de Referencia (LRM)**](language_reference.md).
- Explora cómo funciona internamente el compilador en [**Arquitectura de `nokymac`**](architecture.md).
- ¿Trabajas con un agente IA? Apúntale a [`docs/ai_ready/README.md`](../ai_ready/README.md).
