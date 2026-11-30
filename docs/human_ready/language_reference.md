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

## 13. Seguridad Multi-Agente: Capacidades y Sobres Criptográficos (`HMAC-SHA256`)
Nokyma elimina la **autoridad ambiental**: ninguna función puede acceder al exterior sin recibir un token de capacidad explícito:
- **Sistema de ficheros (`FsCap`):** `fs_sandbox(raiz)`, `fs_narrow(cap, subdir)`, `fs_readonly(cap)`, `fs_is_readonly(cap)`, `fs_write_text` (escritura atómica), `fs_append_text`, `fs_read_text`, `fs_exists`, `fs_delete`, `fs_list_dir`. Bloquea `..`, rutas absolutas y escapes por *symlink*.
- **Red (`NetCap`):** `net_sandbox(["127.0.0.1:*", "api.local:443"])`, `net_narrow(cap, sublista)`, `net_allows(cap, endpoint)`.
- **Criptografía y Sobres Anti-MITM / Anti-Replay:** `sha256(str)`, `hmac_sha256(clave, msg)`, `constant_time_eq(a, b)`, `seal_envelope(secreto, emisor, seq, payload)` y `verify_envelope(secreto, sobre, min_seq) -> EnvelopeResult` (`Verified(emisor, seq, payload) | Rejected(motivo)`).

## 14. Motor Matricial 2D Contiguo (`Matrix`) con Reutilización In-Place Perceus
Matrices `f64` en orden fila-mayor sobre `Arc<Vec<f64>>`. Cuando Perceus pasa un `unique Matrix` en su último uso (`MoveVar`), las operaciones unarias/binarias reutilizan el buffer en memoria sin realojar (`in_place_reuses`):
- Creación y acceso: `matrix_zeros(r, c)`, `matrix_fill(r, c, v)`, `matrix_identity(n)`, `matrix_from_list(r, c, xs)`, `matrix_to_list(m)`, `matrix_rows(m)`, `matrix_cols(m)`, `m.length`, `matrix_get(m, r, c)`, `matrix_set(m, r, c, v)`.
- Álgebra e IA: `matrix_scale`, `matrix_relu`, `matrix_add`, `matrix_sub`, `matrix_hadamard`, `matrix_matmul` (orden cache-friendly `i-k-j`), `matrix_transpose`, `matrix_sum`, `matrix_dot`.

## 15. JSON Canónico y Transacciones Lineales (`KvStore` / `unique KvTx`)
- **JSON determinista (claves ordenadas alfabéticamente para firmas reproducibles):** `json_stringify(valor)`, `json_canonicalize(str)`, `json_valid(str)`, `json_has_key`, `json_get_str`, `json_get_int`, `json_get_float`, `json_get_bool`.
- **Almacén transaccional con Rollback en `Drop`:** `kv_open()`, `kv_begin(store) -> unique KvTx`, `kv_tx_put`, `kv_tx_delete`, `kv_commit(tx)`, `kv_rollback(tx)`, `kv_get`, `kv_has`, `kv_len`, `kv_commit_count`, `kv_rollback_count`, `kv_save_snapshot`, `kv_load_snapshot`. Si un `unique KvTx` sale de ámbito sin `kv_commit`, `PERCEUS_DROP` ejecuta `ROLLBACK` automáticamente.

## 16. Protocolos de Intercambio (`HTTP/1.1`, `QueueCap`, `SftpCap`, `EmailCap`)
- **HTTP/REST (`NetCap`):** `http_listen(cap, addr)`, `http_listener_addr(srv)`, `http_accept_once(srv) -> HttpInbound::HttpReq(metodo, ruta, token, cuerpo, unique HttpReply)` (envía HTTP 500 automáticamente si `HttpReply` cae en `Drop` sin `http_respond`), `http_respond(reply, status, json)`, `http_get(cap, url) -> HttpResult`, `http_post_json(cap, url, json, token) -> HttpResult`.
- **Colas Multi-Agente (`QueueCap`):** `queue_open(max_attempts)`, `queue_push(q, body)`, `queue_lease(q) -> QueueLease` (`QueueItem(unique QueueMsg) | QueueEmpty`), `queue_msg_body`, `queue_msg_attempts`, `queue_ack(msg)`, `queue_nack(msg)`, `queue_len`, `queue_dlq_len`, `queue_acked_count`, `queue_requeued_count`. Si `unique QueueMsg` muere en `Drop` sin `queue_ack`, se reencola automáticamente o pasa a *Dead-Letter Queue*.
- **SFTP y Email:** `sftp_connect(net, ep, fs)`, `sftp_put` / `sftp_get` (con verificación de integridad `.sha256`), `sftp_list`; `email_sandbox(net, smtp_ep, dominios_permitidos, spool_fs)`, `email_send` (bloquea exfiltración a dominios externos e inyección CRLF), `email_sent_count`.



