# Nokyma Language Reference Manual (LRM)

Nokyma es un lenguaje estático, fuertemente tipado y orientado a expresiones, diseñado para flujos verticales de datos (Share-Nothing).

## 1. Tipos de Datos Primitivos
- `Int`: Enteros de 64 bits.
- `Float`: Coma flotante de 64 bits.
- `Bool`: Valores lógicos (`true`, `false`).
- `String`: Cadenas de texto UTF-8.
- `Tensor`: Tipo nativo para estructuras de datos multidimensionales (IA).
- `Unit`: Representa la ausencia de valor (equivalente a `void`).

## 2. Variables y Mutabilidad
Las variables se declaran con `let` y son **inmutables por defecto**. Para permitir la reasignación explícita debe usarse `let mut`. El sombreado (*shadowing*) está permitido para transformaciones sucesivas.
```nokyma
let x = 10
let x = x + 5     // Legal: shadowing creando una nueva variable
let mut acc = 0
acc = acc + x     // Legal: 'acc' fue declarada como mutable
// x = 20         // Error de compilación: Error de inmutabilidad
```

## 3. Calificadores Lineales (Propiedad)
En la firma de las funciones, los argumentos complejos deben declarar su propiedad:
- `unique`: El que llama cede la propiedad. La función consumirá la variable destructivamente. Puede pasarse a hilos (`spawn`).
- `borrow`: Préstamo de solo lectura. No puede escapar del hilo actual.

## 4. Estructuras de Control (Expresiones y Bucles)
Nokyma está orientado a expresiones. Un `if/else` devuelve un valor, lo que permite asignaciones directas. Para iteración controlada por condición booleana se usa `while`:
```nokyma
let estado = if data.length > 0 { "valido" } else { "invalido" }

let mut i = 0
while i < 5 {
    i = i + 1
}
```

## 5. El Operador Pipeline (`|>`)
Diseñado para la composición de funciones matemáticas sin anidamiento de paréntesis. El resultado de la izquierda se inyecta como el **primer argumento** de la función de la derecha.
```nokyma
// En lugar de: compute(normalize(data), 42)
let res = data |> normalize |> compute(42)
```

## 6. Design by Contract (Precondiciones)
Las funciones deben declarar sus reglas de negocio estáticamente usando `requires`. La Máquina Virtual abortará la ejecución si se violan.
```nokyma
fn transfer(unique origen: Account, amount: Int) -> Unit
    requires amount > 0
{ ... }
```

## 7. Concurrencia Share-Nothing
Se lanza un nuevo hilo/fibra con la palabra clave `spawn`. El compilador verificará que el hilo no capture ninguna variable marcada como `borrow`.
```nokyma
spawn auditoria_log |> enviar_evento
```
