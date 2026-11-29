# Compiler Architecture (`nokymac` v1.0)

`nokymac` is a modular multi-pass compiler written in Rust.

1. **Frontend & Module Loader (`src/frontend/`):**
   - `loader.rs` resolves multi-file `import "path.nk"` graphs deterministically (deduplicating diamond imports and detecting cycles).
   - `lexer.rs` (`logos`) and `parser/` (`mod.rs`, `decl.rs`, `stmt.rs`, `expr.rs`) implement an LL(1) recursive descent parser producing a serializable AST.
2. **Type Checker, Linearity & Concurrency (`src/semantic/typecheck/`):**
   - Validates types, strict immutability (`mut`), exhaustive `match` (`match_check.rs`), static contracts (`requires`/`ensures`/`where`), linear ownership (`linearity.rs` tracking `unique` vs `borrow` and use-after-move), and Share-Nothing captures (`captures.rs`, `task`, `Channel[T]`).
3. **Lowering (`src/ir/lower/`):**
   - Desugars pipelines (`|>`) and `list.push(...)` into Nokyma IR (`mod.rs`) and injects `IrStmt::Assert` for preconditions, recursive postconditions, and refined types (`contracts.rs`).
4. **Perceus Optimizer (`src/ir/perceus.rs`):**
   - Runs a backward liveness analysis (with fixed-point iteration for `while` loops) over Nokyma IR to inject deterministic `Dup`, `Drop`, and `Move` operations without a Garbage Collector.
5. **Bytecode Backend & Reference IR VM (`src/runtime/`):**
   - `runtime/bytecode/` (`opcodes.rs`, `compiler.rs`, `vm.rs`) compiles post-Perceus IR to a flat stack-based bytecode ISA, supports `nokymac disasm`, and executes on `BytecodeVm` with isolated call frames, observable `MemoryStats`, and real OS-thread Share-Nothing concurrency.
   - `runtime/vm/` (`mod.rs`, `ops.rs`, `builtins.rs`, `match_eval.rs`, `concurrency.rs`) provides shared runtime primitives (stdlib, `ChannelHandle`, pattern matching, arithmetic) and the reference IR interpreter (`nokymac run --ir`).
6. **AI-Ready Diagnostics (`src/diagnostics.rs`):**
   - Maps byte spans to `file:line:col` with source snippets and emits structured JSON diagnostics via `nokymac check --json`.
