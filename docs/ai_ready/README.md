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

# Generate API Docs Portal, OpenAPI 3.1 JSON & Stdlib/Modules Markdown
cargo run --quiet -- doc --out docs/api demo

# Launch official Model Context Protocol (MCP) JSON-RPC 2.0 server over stdio
cargo run --quiet -- mcp

# Full compiler & runtime regression suite (92 integration tests across 14 suites)
cargo test
```

---

## 3. Repository Engineering Invariants (When Editing `nokymac`)

1. **Modular Files:** Keep responsibilities split across focused submodules (never bloat a single file).
2. **Dual-VM Parity:** Any new IR construct or builtin MUST behave identically in `src/runtime/bytecode/` (default) and `src/runtime/vm/` (`--ir`). Share runtime helpers via `pub(crate)` in `src/runtime/vm/`.
3. **Zero Unnecessary Crates:** `Cargo.toml` intentionally depends only on `logos` and `serde`.
4. **Dual Documentation & API Docs Sync:** Any syntax, semantic, or stdlib change MUST update `docs/ai_ready/`, `docs/human_ready/`, and `cargo run -- doc --out docs/api demo`, passing `cargo test` with 0 warnings.
5. **Verified Reference Demos:** Never break existing demos in `demo/`, including the full-stack PostgreSQL + Transactional Outbox + MongoDB CQRS microservice in `demo/pet_shop/` (`server.nk`, `e2e_verify.nk`).
