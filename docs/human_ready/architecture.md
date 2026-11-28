# Compiler Architecture

`nokymac` is a multi-pass compiler written in Rust.

1. **Frontend (Lexer & Parser):** Uses `logos` for tokenization and a custom LL(1) recursive descent parser.
2. **Type Checker:** Validates function signatures, tracks `unique` vs `borrow` semantics, and runs Capture Analysis to enforce Share-Nothing concurrency.
3. **Lowering (AST -> IR):** Desugars pipelines and translates AST into a flat Intermediate Representation. Injects `Assert` instructions for contracts.
4. **Perceus Optimizer:** Runs a backward liveness analysis over the IR to inject deterministic memory management (`Drop`, `Move`, `Dup`).
5. **Nokyma VM:** A stack-based runtime that executes the optimized IR, ensuring memory safety without a Garbage Collector.
