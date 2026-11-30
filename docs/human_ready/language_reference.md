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

## 7. Concurrencia Share-Nothing (`task`, `Channel[T]`, `spawn`, `sync`)
Las unidades concurrentes se declaran con `task` (no aceptan parámetros `borrow`) y se ejecutan en hilos reales aislados con `spawn`. El bloque `sync { ... }` garantiza **concurrencia estructurada**: espera a que todos los hilos lanzados dentro finalicen y propaga cualquier error o violación de contrato. La comunicación entre hilos se realiza exclusivamente mediante canales tipados `Channel[T]` (`channel()`, `send(ch, val)`, `recv(ch)`):
```nokyma
task duplicador(entrada: Channel[Int], salida: Channel[Int]) {
    let v = recv(entrada)
    send(salida, v * 2)
}

let ch_in: Channel[Int] = channel()
let ch_out: Channel[Int] = channel()
sync {
    spawn duplicador(ch_in, ch_out)
    send(ch_in, 21)
}
let res = recv(ch_out) // 42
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

## 10. Módulos Multi-Archivo (`import`)
Los proyectos pueden dividirse en múltiples archivos `.nk` usando rutas relativas explícitas. El cargador resuelve grafos en diamante sin duplicar declaraciones y aborta en caso de ciclos de importación:
```nokyma
import "math_utils.nk"

fn main() -> Int {
    return calcular_valor()
}
```

## 11. Librería Estándar Mínima (`stdlib`)
Funciones integradas disponibles en todo programa Nokyma (con tipado estático verificado en compilación):
- `print(valor) -> Unit`: imprime la representación legible de cualquier valor por salida estándar.
- `to_string(valor) -> String`: convierte cualquier valor (`Int`, `Float`, `Bool`, `String`, `List`, `Struct`, `Enum`, `Tensor`) a texto.
- `to_int(valor) -> Int`: convierte `Int`, `Float` (truncado), `Bool` (`0`/`1`) o `String` numérico a `Int`.
- `to_float(valor) -> Float`: convierte `Float`, `Int` o `String` numérico a `Float`.
- `channel() -> Channel[T]`, `send(canal, valor) -> Unit`, `recv(canal) -> T`: primitivas de comunicación Share-Nothing entre hilos.

## 12. Interfaces (`interface` / `impl`) y Herencia Liskov de Contratos
Las interfaces declaran contratos estructurales explícitos usando el tipo abstracto `Self` y cláusulas `requires`/`ensures`. Cada bloque `impl Interfaz for Tipo` es validado en compilación (cobertura completa de métodos, aridad, tipos y calificadores `unique`/`borrow`), **hereda automáticamente los contratos de la interfaz**, y se resuelve por despacho estático (cero coste de vtable) admitiendo `instancia.metodo(...)`, `Tipo::metodo(instancia, ...)` y `instancia |> Tipo::metodo(...)`:
```nokyma
interface Validador {
    fn validar(borrow self: Self, clave: String) -> Bool
        requires clave.length > 0
}

struct ValidadorLocal { prefijo: String }

impl Validador for ValidadorLocal {
    fn validar(borrow self: Self, clave: String) -> Bool {
        return clave.length >= self.prefijo.length
    }
}
```


