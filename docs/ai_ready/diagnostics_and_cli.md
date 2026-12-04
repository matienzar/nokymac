# Nokyma CLI, AOT Build, Signed Packages & Native MCP Server (`Fase 4` — AI-Ready)

This specification defines the CLI commands, native AOT compilation, cryptographic multi-agent package verification (`nokyma.pkg.json` / `nokyma.policy.json`), and **Model Context Protocol (MCP)** JSON-RPC 2.0 interface built into `nokymac`.

---

## 1. CLI Commands

| Command | Purpose |
| :--- | :--- |
| `nokymac check [--json] <file.nk>` | Validate imports (including `nokyma.policy.json` Ed25519/AST/capability audit), interfaces, types, linearity, Share-Nothing |
| `nokymac build [--native] [--emit-c] [-o <out>] <file.nk>` | Compile Perceus-optimized `Nokyma IR` to native ELF executable (`gcc -O3 -march=native` SIMD) or ISO C11 |
| `nokymac pkg keygen [--seed <hex>]` | Generate an asymmetric **Ed25519 (RFC 8032)** keypair JSON (`public_key`, `secret_key`) |
| `nokymac pkg sign <entry.nk> --name <n> --version <v> --key <sk>` | Compute canonical AST SHA-256 + capability profile and write Ed25519-signed `nokyma.pkg.json` |
| `nokymac pkg verify <entry.nk> [--pubkey <pk>] [--allow-caps ...]` | Verify Ed25519 signature, live AST SHA-256 integrity, and declarative capability ceiling |
| `nokymac check-config [--json] <dir> <stage>` | Validate hierarchical CI/CD JSON config (`default.json` + `<stage>.json`) |
| `nokymac inspect [--json] [--with-docs] <file.nk>` | Emit AI-First contract header (0 body/comments by default; `--with-docs` includes `///`) |
| `nokymac run [--ir] [--max-steps N] [--max-alloc N] <file.nk>` | Execute on `BytecodeVm` (or `--ir`) with optional CPU/memory quotas |
| `nokymac disasm <file.nk>` | Deterministic bytecode & Perceus (`PERCEUS_DUP`/`DROP`/`MOVE_VAR`) listing |
| `nokymac doc [--out <dir>] [<path>]` | Compile-check all `///` `.nk` doctests and generate HTML API Portal, OpenAPI 3.1, Markdown, `llms-full.txt`, and `.jsonl` |
| `nokymac mcp` | Start official **MCP JSON-RPC 2.0 server** over `stdio` |

---

## 2. Zero-Trust Supply-Chain Policy (`nokyma.policy.json`)

When `nokyma.policy.json` is present next to an entry `.nk` file, `nokymac` (`check`, `run`, `build`, `inspect`, `mcp`) **automatically verifies every external `import` before compilation**:

```json
{
  "default_allow_caps": ["PURE_COMPUTATION"],
  "dependencies": {
    "../vendor/pure_pricing": {
      "pubkey": "c853ad0f0cd2b619aea92ceec4fd56a24d6499d584ce79257e45cfd8139b60a7",
      "allow_caps": ["PURE_COMPUTATION"]
    }
  }
}
```
1. Verifies the package's **Ed25519 signature** in `nokyma.pkg.json` against `pubkey`.
2. Recomputes the **comment-invariant canonical AST SHA-256** of the `.nk` source and rejects post-signing code tampering.
3. Enforces `allow_caps` (`["PURE_COMPUTATION"]` rejects any `FsCap`, `NetCap`, `EnvCap`, `ConfigCap`, `PgCap`, `MongoCap`, `QueueCap`, `SftpCap`, `EmailCap`).

---

## 3. Native MCP Server (`nokymac mcp` — JSON-RPC 2.0 `stdio`)

Exposes `nokyma_check`, `nokyma_inspect`, `nokyma_run` (with mandatory `max_steps` / `max_alloc` quotas), and `nokyma_disasm` over `stdio`.
