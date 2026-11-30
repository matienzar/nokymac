# Nokyma AI-Ready Documentation Index (`llms.txt` Protocol)

> **Audience:** Autonomous AI coding agents and LLMs generating `.nk` code or extending the `nokymac` compiler.
> **Goal:** Zero ambiguity, minimal tokens, first-pass compilation, and deterministic self-correction.

---

## 1. Fast Context Routing (Read Only What You Need)

| Your Task | Mandatory Reading Order |
| :--- | :--- |
| **Write or refactor `.nk` programs** | 1. [`system_prompt.md`](system_prompt.md) → 2. [`grammar.ebnf`](grammar.ebnf) → 3. [`diagnostics_and_cli.md`](diagnostics_and_cli.md) |
| **Debug memory, linearity, or concurrency errors** | 1. [`memory_rules.md`](memory_rules.md) → 2. [`diagnostics_and_cli.md`](diagnostics_and_cli.md) |
| **Extend the `nokymac` Rust compiler** | 1. [`../human_ready/architecture.md`](../human_ready/architecture.md) → 2. [`memory_rules.md`](memory_rules.md) → 3. [`grammar.ebnf`](grammar.ebnf) |

---

## 2. Canonical Verification Commands

```bash
# Machine-readable static check (ALWAYS run this first on generated .nk files)
cargo run --quiet -- check --json <path/to/file.nk>

# Extract AI-First contract header (interfaces, contracts & required capabilities — 0 body/comment noise)
cargo run --quiet -- inspect <path/to/file.nk>
cargo run --quiet -- inspect --json <path/to/file.nk>

# Execute on Bytecode VM (with optional deterministic CPU/memory budgets)
cargo run --quiet -- run --max-steps 50000 --max-alloc 16384 <path/to/file.nk>

# Execute on Reference IR VM (verbose Perceus/contract trace, parity check)
cargo run --quiet -- run --ir <path/to/file.nk>

# Inspect compiled bytecode (verify PERCEUS_DUP/DROP, MOVE_VAR, ASSERT, SPAWN, SYNC)
cargo run --quiet -- disasm <path/to/file.nk>

# Launch official Model Context Protocol (MCP) JSON-RPC 2.0 server over stdio
cargo run --quiet -- mcp

# Full compiler & runtime regression suite (85 integration tests across 12 suites)
cargo test
```

---

## 3. Repository Engineering Invariants (When Editing `nokymac`)

1. **Modular Files:** Keep responsibilities split across focused submodules (never bloat a single file).
2. **Dual-VM Parity:** Any new IR construct or builtin MUST behave identically in `src/runtime/bytecode/` (default) and `src/runtime/vm/` (`--ir`). Share runtime helpers via `pub(crate)` in `src/runtime/vm/`.
3. **Zero Unnecessary Crates:** `Cargo.toml` intentionally depends only on `logos` and `serde`.
4. **Dual Documentation Sync:** Any syntax, semantic, or CLI change MUST update both `docs/ai_ready/` and `docs/human_ready/` and pass `cargo test` with 0 warnings.
5. **Verified Reference Demos:** Never break existing demos in `demo/` (`hello_world.nk`, `loop_and_contracts.nk`, `result_and_lists.nk`, `linearity_and_refinements.nk`, `concurrent_pipeline.nk`, `modular_app/main.nk`). Note: `demo/pet_shop/create_pet.nk` is a Phase-2 conceptual design target, not executed by `v1.0` tests.
