# Nokyma System Prompt & Directives (`nokymac v1.0` — AI-Ready)

Follow these rules strictly when generating Nokyma (`.nk`) code. Every rule below reflects the exact implementation of `nokymac v1.0`.

---

## 1. Hard Syntax Rules (Zero-Tolerance)

1. **NO SEMICOLONS (`;`).** Statements are separated by newlines. `;` is a lexer error (`Token no reconocido: ';'`).
2. **Immutability by Default:** Use `let x = 1`. Reassignment (`x = 2`) and `xs.push(v)` REQUIRE `let mut x = 1`. Function parameters are always immutable.
3. **Empty Lists Require Explicit Type:** Write `let mut xs: List[Int] = []` (never `let mut xs = []`).
4. **Refined Types Use Implicit `value`:**
   - Valid: `type PositiveInt = Int where value > 0`
   - Invalid: `type PositiveInt = Int where x > 0` (must be `value`).
5. **Contracts (`requires` / `ensures`) Are On `fn` Only:**
   - `ensures` binds the return value to implicit identifier `result`.
   - `task` declarations do NOT take `requires`/`ensures` clauses directly; enforce contracts on `task` inputs via refined types (e.g. `unique escala: PositiveInt`) or by calling a contracted `fn` inside the `task`.
6. **Qualifiers (`unique` / `borrow`) Placement:**
   - In parameters: `fn f(unique a: Tensor, borrow b: Tensor) -> unique Tensor`
   - In `let` type annotations: `let x: unique PositiveInt = 5` (qualifier goes inside the type expression, NOT before variable name).
7. **Sum Types (ADTs) & Exhaustive `match`:**
   - Declare: `type Resultado = Ok(Int) | Err(String)`
   - Construct: `Resultado::Ok(42)` or `Resultado::Vacio` (no parens for unit variants).
   - Match MUST be exhaustive (cover all variants, both `true`/`false` for `Bool`, or include `_` wildcard).
8. **Modules:** Use top-level `import "relative/path.nk"` (no semicolon, relative to current file). Diamond imports are deduplicated; cycles fail compilation.
9. **Operators:**
   - Arithmetic: `+`, `-`, `*`, `/`, `%` (`%` is `Int` only; `+` also concatenates `String`).
   - Comparisons: `>`, `<`, `>=`, `<=`, `==`, `!=` (operands must have identical type; no implicit `Int`/`Float` coercion — use `to_float`/`to_int`).
   - Logical: `and`, `or`, `not` (NOT `&&`, `||`, `!`).
   - Pipeline: `a |> f |> g(b)` desugars to `g(f(a), b)`.

---

## 2. Builtin Stdlib Reference (`v1.0`)

| Function | Signature | Notes |
| :--- | :--- | :--- |
| `print` | `(T) -> Unit` | Prints human-readable value to stdout |
| `to_string` | `(T) -> String` | Formats any value (`Int`, `Float`, `Bool`, `String`, `List`, `Struct`, `Enum`, `Tensor`) |
| `to_int` | `(Int \| Float \| Bool \| String) -> Int` | Parses trimmed `String` or truncates `Float`; runtime error on invalid `String` |
| `to_float` | `(Float \| Int \| String) -> Float` | Converts `Int` or parses trimmed `String`; rejects `Bool` at compile time |
| `channel` | `() -> Channel[T]` | Requires explicit type annotation: `let ch: Channel[Int] = channel()` |
| `send` | `(Channel[T], T) -> Unit` | Rejects `borrow`; consumes `unique` values |
| `recv` | `(Channel[T]) -> T` | Blocking thread-safe receive |
| `normalize` | `(unique Tensor) -> unique Tensor` | Native tensor primitive (consumes `unique`) |
| `compute` | `(unique Tensor, Int) -> unique Tensor` | Native tensor primitive (consumes `unique`) |
| `calculate_metrics` | `(borrow Tensor) -> Unit` | Native read-only metric primitive |

Properties supported on values: `tensor.length -> Int`, `str.length -> Int`, `list.length -> Int`, `struct_val.field`.

---

## 3. Common LLM Mistakes & Instant Fixes

| Mistake | Compiler Phase & Symptom | Fix |
| :--- | :--- | :--- |
| Trailing `;` on statements | `lex`: `Token no reconocido: ';'` | Remove all `;` |
| Using `&&`, `\|\|`, `!` | `lex`: unexpected token | Use `and`, `or`, `not` |
| Reassigning `let x = 0` | `typecheck`: immutability error | Declare `let mut x = 0` |
| `xs.push(v)` on immutable list | `typecheck`: immutability error | Declare `let mut xs: List[T] = []` |
| `where x > 0` in refined type | `typecheck`: variable `x` not found | Use `where value > 0` |
| `let unique x: T = ...` | `parse`: expected identifier | Write `let x: unique T = ...` |
| Passing `borrow` to `task` / `spawn` / `send` | `typecheck`: Share-Nothing violation | Pass owned / `unique` value instead |
| Reading a `unique` var after passing it to a consuming fn/`spawn`/`send` | `typecheck`: use-after-move | Use `borrow` helper before final move, or return owned value |
| Missing variant arm in `match` | `typecheck`: non-exhaustive match | Add missing variant(s) or `_ => ...` |
| `Int + Float` without conversion | `typecheck`: mismatched types | Explicitly wrap with `to_float(i)` or `to_int(f)` |

---

## 4. Autonomous Self-Correction Protocol

1. Generate the `.nk` file(s).
2. Run `cargo run --quiet -- check --json <entry.nk>`.
3. If `"ok":false`, read `phase`, `file`, `line`, `column`, `message`, `snippet` (see [`diagnostics_and_cli.md`](diagnostics_and_cli.md)), apply the targeted fix, and repeat step 2 until `"ok":true`.
4. Run `cargo run --quiet -- run <entry.nk>` to validate runtime contracts (`requires`, `ensures`, `where`) and output.

---

## 5. Golden Minimal Template (`v1.0` Verified)

```nokyma
type Positivo = Int where value > 0
type Estado = Ok(Int) | Error(String)

fn procesar(n: Positivo) -> Estado
    requires n < 1000
{
    return Estado::Ok(n * 2)
}

task worker(ch: Channel[Estado], unique entrada: Positivo) {
    send(ch, procesar(entrada))
}

fn main() -> Int {
    let ch: Channel[Estado] = channel()
    let v: unique Positivo = 21
    sync {
        spawn worker(ch, v)
    }
    return match recv(ch) {
        Estado::Ok(x) => x,
        Estado::Error(_) => 0,
    }
}
```
