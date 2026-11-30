# Nokyma Memory, Linearity & Share-Nothing Rules (`v1.0` — AI-Ready)

This file specifies the exact static and runtime invariants enforced by `src/semantic/typecheck/linearity.rs`, `src/semantic/typecheck/captures.rs`, `src/ir/perceus.rs`, and `src/runtime/bytecode/vm.rs`.

---

## 1. Linear Ownership (`unique` vs `borrow`)

| Qualifier | Meaning | Allowed Operations | Forbidden Operations (Compile-Time Error) |
| :--- | :--- | :--- | :--- |
| `unique` | Exclusive ownership | Read fields (`.length`), pass to `borrow` param, move into `unique` param / pipeline / `spawn` / `send` (once) | Reading or moving again after consumption (**use-after-move**); consuming an outer `unique` variable inside a `while` loop |
| `borrow` | Read-only temporary view | Read fields, pass to another `borrow` param | Promoting/passing to `unique` param, returning as `unique`, passing into `task`, `spawn`, or `send` |
| *(unqualified)* | Owned value (`Int`, `Float`, `Bool`, `String`, `List`, `Struct`, `Enum`, `Channel`) | Copy/share via Perceus `Dup`, move on final use | Reassigning without `let mut` |

### Control-Flow Linearity Rules
- **Branch Divergence Guard:** If an `if` branch diverges (`return`, `break`, `continue`), moves inside that branch do NOT poison the post-`if` environment.
- **Branch Merging:** If a `unique` variable is consumed in either non-diverging branch of an `if`/`else`, it is considered consumed after the `if`.
- **Loops (`while`):** Consuming a `unique` variable declared outside the `while` body is rejected statically (would fail on iteration 2). Moving a `unique` variable declared *inside* the loop body is allowed.

---

## 2. Perceus Optimizer (`src/ir/perceus.rs`)

Operates on `Nokyma IR` via backward liveness analysis (no GC, no runtime cycle collector):

1. **Right-to-Left Expression Liveness:** Compound expressions (`Binary`, `Call`, `StructInit`, `ListLiteral`, `EnumInit`, `Index`) are analyzed right-to-left so `y = y + y` emits `Dup(y)` + `Var(y)` + `Move(y)` instead of double-moving `y`.
2. **`Move` (In-Place Consumption):** The last live read of an owned variable is lowered to `IrExpr::Move(name)` (`OpCode::MoveVar`).
3. **`Dup` (Reference Increment):** Non-final reads of owned variables emit `IrStmt::Dup(name)` (`OpCode::Dup`) prior to the statement.
4. **`Drop` (Deterministic Deallocation):** Emitted automatically for:
   - Unused owned function parameters.
   - Variables that go dead after their last use or assignment.
   - Branch-exclusive cleanup on `if`: variables live in the `else` branch (or post-`if`) that become dead in an early-return `then` branch get an explicit `Drop` inside that branch (enabling deterministic resource cleanup / transaction rollback).
5. **Loops (`while`):** Backward liveness runs to a **fixed point** so variables needed across iterations stay live (`Var`/`Dup`) instead of being prematurely moved on iteration 1.
6. **`match` Pattern Isolation:** Pattern-bound variables are scoped to their arm and restored on `EndMatchArm` without corrupting outer shadowed variables.

---

## 3. Share-Nothing Concurrency (`task`, `spawn`, `sync`, `Channel[T]`)

1. **`task` Signature Rule:** `task` declarations CANNOT accept `borrow` parameters (enforced in `typecheck/mod.rs`).
2. **Capture Isolation (`spawn`):**
   - Static check (`captures.rs`): rejects any `borrow` variable referenced directly or nested inside `ListLiteral`, `StructInit`, `EnumInit`, or `Call` arguments inside `spawn`.
   - Runtime (`bytecode/vm.rs` & `vm/concurrency.rs`): extracts only captured variables into an isolated `child_env` (moving `Move` captures out of parent env) and launches a real OS thread (`std::thread::spawn`).
3. **Structured Concurrency (`sync`):**
   - Every `sync { ... }` pushes a thread handle scope (`EnterSync`) and joins ALL spawned threads on exit (`ExitSync`), including early `return`, `break`, `continue`, or runtime error.
   - Any runtime panic or contract violation (`requires`/`ensures`/`where`) in a child thread propagates deterministically out of `sync` as an error.
4. **Typed Channels (`Channel[T]`):**
   - Backed by thread-safe `mpsc::Sender` + `Arc<Mutex<mpsc::Receiver>>`.
   - `send(ch, val)` enforces `val: T`, rejects `borrow`, and consumes `unique` ownership.
   - `recv(ch)` blocks until a message of type `T` arrives.

---

## 4. Perceus RAII Linear Resources & Zero-Copy `Matrix` Reuse (`Fase 2`)

1. **Zero-Copy `Matrix` Mutation (`in_place_reuses`):**
   - `Matrix` wraps `Arc<Vec<f64>>`. When Perceus emits `MoveVar` (final use of `unique Matrix`), `Arc::try_unwrap` succeeds (`strong_count == 1`), mutating the `f64` buffer in-place with **0 heap allocations** (`matrix_scale`, `matrix_relu`, `matrix_add`, `matrix_sub`, `matrix_hadamard`, `matrix_set`).
2. **Deterministic `PERCEUS_DROP` Cleanup on Linear Resources:**
   - `unique KvTx`: if dropped without `kv_commit(tx)` (e.g. early `return` on validation failure), `Drop` executes **`ROLLBACK`** automatically and increments `rollbacks`.
   - `unique HttpReply`: if dropped without `http_respond(reply, status, body)`, `Drop` writes **`HTTP/1.1 500 Internal Server Error`** and closes the TCP socket cleanly (never hangs clients).
   - `unique QueueMsg`: if dropped without `queue_ack(msg)`, `Drop` **requeues** the message automatically (or moves it to the Dead-Letter Queue once `attempts >= max_attempts`).

