# Nokyma AI-Ready Documentation Index (`llms.txt` Protocol)

> **Audience:** Autonomous AI coding agents and LLMs generating `.nk` code, fine-tuning/RAG pipelines, or extending the `nokymac` compiler.
> **Goal:** Zero ambiguity, minimal tokens, first-pass compilation, single-pass optimal runtime, and deterministic self-correction.

---

## 1. Fast Context Routing (Read Only What You Need)

| Your Task | Mandatory Reading Order |
| :--- | :--- |
| **Write or refactor `.nk` programs** | 1. [`system_prompt.md`](system_prompt.md) → 2. [`grammar.ebnf`](grammar.ebnf) → 3. [`diagnostics_and_cli.md`](diagnostics_and_cli.md) |
| **Ingest full single-file RAG / SFT corpus** | 1. [`../api/llms.txt`](../api/llms.txt) → 2. [`../api/llms-full.txt`](../api/llms-full.txt) → 3. [`../api/llm_training_examples.jsonl`](../api/llm_training_examples.jsonl) |
| **Debug memory, linearity, or concurrency errors** | 1. [`memory_rules.md`](memory_rules.md) → 2. [`diagnostics_and_cli.md`](diagnostics_and_cli.md) |
| **Extend the `nokymac` Rust compiler** | 1. [`../human_ready/architecture.md`](../human_ready/architecture.md) → 2. [`memory_rules.md`](memory_rules.md) → 3. `cargo doc --no-deps` |

---

## 2. Canonical Verification Commands

```bash
# Machine-readable static check (ALWAYS run this first on generated .nk files)
cargo run --quiet -- check --json <path/to/file.nk>

# Validate multi-stage CI/CD JSON configurations (default.json + <stage>.json)
cargo run --quiet -- check-config --json demo/pet_shop/config prod

# Extract AI-First contract header (0 body/comment noise by default; --with-docs opt-in)
cargo run --quiet -- inspect <path/to/file.nk>
cargo run --quiet -- inspect --json <path/to/file.nk>

# Execute on Bytecode VM (with optional deterministic CPU/memory budgets)
cargo run --quiet -- run --max-steps 50000 --max-alloc 16384 <path/to/file.nk>

# Execute on Reference IR VM (verbose Perceus/contract trace, parity check)
cargo run --quiet -- run --ir <path/to/file.nk>

# Inspect compiled bytecode (verify PERCEUS_DUP/DROP, MOVE_VAR, ASSERT, SPAWN, SYNC)
cargo run --quiet -- disasm <path/to/file.nk>

# Compile Perceus-optimized Nokyma IR to native ELF executable (-O3 SIMD)
cargo run --quiet -- build --native -o /tmp/app_bin <path/to/file.nk>

# Sign or verify multi-agent packages with Ed25519 + canonical AST SHA-256 + capability policy
cargo run --quiet -- pkg verify demo/signed_packages/vendor/pure_pricing/lib.nk --allow-caps PURE_COMPUTATION

# Verify all /// .nk doctests & generate HTML Portal, OpenAPI 3.1, Markdown & LLM JSONL Corpus
cargo run --quiet -- doc --out docs/api demo

# Launch official Model Context Protocol (MCP) JSON-RPC 2.0 server over stdio
cargo run --quiet -- mcp

# Full Cargo Workspace regression suite (11 crates, 22 integration suites + 7 Rust doctests)
REQUIRE_DB_TESTS=1 cargo test --workspace
```

---

## 3. Repository Engineering Invariants (When Editing `nokymac`)

1. **Modular Files:** Keep responsibilities split across focused submodules (never bloat a single file).
2. **Dual-VM Parity:** Any new IR construct or builtin MUST behave identically in `src/runtime/bytecode/` (default) and `src/runtime/vm/` (`--ir`).
3. **Zero Unnecessary Crates:** `Cargo.toml` intentionally depends only on `logos` and `serde`.
4. **100% Catalog & Doctest Verification:** Every builtin in `src/stdlib/` MUST have named parameters and a compilable `.nk` example in `src/stdlib/docs_catalog.rs` (enforced by `tests/p3_04_stdlib_catalog_rustdoc_and_jsonl.rs`).
5. **Dual Documentation & API Docs Sync:** Any syntax, semantic, or stdlib change MUST update `docs/ai_ready/`, `docs/human_ready/`, and `cargo run -- doc --out docs/api demo`, passing `cargo test` and `cargo doc --no-deps` with 0 warnings.
