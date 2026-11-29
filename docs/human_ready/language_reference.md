# Nokyma Language Reference Manual (LRM)

Nokyma es un lenguaje estático, fuertemente tipado y orientado a expresiones, diseñado para flujos verticales de datos (Share-Nothing).

## 1. Tipos de Datos Primitivos
- `Int`: Enteros de 64 bits (`+`, `-`, `*`, `/`, `%`, comparaciones, unario `-`).
- `Float`: Coma flotante de 64 bits (`+`, `-`, `*`, `/`, comparaciones, unario `-`).
- `Bool`: Valores lógicos (`true`, `false`, `and`, `or`, `not`, `==`, `!=`).
- `String`: Cadenas de texto UTF-8 (concatenación `+`, `==`, `!=`, propiedad `.length`).
- `Tensor`: Tipo nativo para estructuras de datos multidimensionales (IA, propiedad `.length`).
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
Nokyma está orientado a expresiones. Un `if / else if / else` devuelve un valor cuyas ramas deben coincidir en tipo (salvo ramas divergentes con `return`/`break`/`continue`). Para iteración controlada por condición booleana se usa `while`, con soporte para `break` y `continue`:
```nokyma
let estado = if data.length > 50 {
    "alto"
} else if data.length > 0 {
    "valido"
} else {
    "invalido"
}

let mut i = 0
while i < 10 {
    i = i + 1
    if i % 2 == 0 { continue }
    if i == 7 { break }
}
```

## 5. El Operador Pipeline (`|>`)
Diseñado para la composición de funciones matemáticas sin anidamiento de paréntesis. El resultado de la izquierda se inyecta como el **primer argumento** de la función de la derecha.
```nokyma
// En lugar de: compute(normalize(data), 42)
let res = data |> normalize |> compute(42)
```

## 6. Design by Contract (`requires` y `ensures`)
Las funciones declaran sus precondiciones (`requires`) y postcondiciones (`ensures`, usando el símbolo `result`). El `TypeChecker` verifica estáticamente que ambos contratos evalúen a `Bool` con tipos válidos, y la Máquina Virtual valida las postcondiciones en **todas** las salidas de la función (incluyendo retornos tempranos y expresiones implícitas).
```nokyma
fn clamp(x: Int) -> Int
    ensures result >= 0
{
    if x < 0 { return 0 }
    return x
}
```

## 7. Concurrencia Share-Nothing
Se lanza un nuevo hilo/fibra con la palabra clave `spawn`. El compilador verificará que el hilo no capture ninguna variable marcada como `borrow`.
```nokyma
spawn auditoria_log |> enviar_evento
```

## 8. Colecciones (`List[T]`), Tipos Suma (ADTs) y `match` Exhaustivo
Nokyma soporta listas homogéneas tipadas (`List[T]`) con indexación segura, `.length` y `.push(valor)` (solo sobre listas `let mut`), así como Tipos Suma sin excepciones evaluados mediante `match` exhaustivo:
```nokyma
type Resultado = Ok(Int) | Err(String)

let mut nums: List[Int] = []
nums.push(42)
let primero = nums[0]

let res = Resultado::Ok(primero)
let salida = match res {
    Resultado::Ok(v) => v * 2,
    Err(_) => 0,
}
```

## 9. Tipos Refinados (`where`) y Linealidad Estricta
Los tipos pueden refinarse con predicados booleanos sobre `value` que el compilador valida estáticamente y verifica en tiempo de ejecución en parámetros, retornos, declaraciones `let` tipadas y reasignaciones:
```nokyma
type PositiveInt = Int where value > 0
type NonEmptyString = String where value.length > 0

fn doble(n: PositiveInt) -> PositiveInt {
    return n * 2
}
```
Además, el analizador lineal impide en tiempo de compilación:
- Usar una variable `unique` tras ceder su propiedad (*use-after-move*) en una llamada, pipeline o `spawn`.
- Pasar o devolver una variable `borrow` donde se exige propiedad `unique`.
- Consumir dentro de un bucle `while` una variable `unique` declarada fuera del mismo.
