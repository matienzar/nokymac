# Nokyma CLI, Introspection & Native MCP Server (`Fase 3` — AI-Ready)

This specification defines the CLI commands, JSON schemas, multi-stage CI/CD configuration check, LLM training corpus artifacts, and **Model Context Protocol (MCP)** JSON-RPC 2.0 interface built into `nokymac`.

---

## 1. CLI Commands

| Command | Purpose |
| :--- | :--- |
| `nokymac check [--json] <file.nk>` | Validate imports, interfaces, types, linearity, exhaustiveness, Share-Nothing |
| `nokymac check-config [--json] <dir> <stage>` | Validate hierarchical CI/CD JSON config (`default.json` + `<stage>.json`) catching unknown keys & type mismatches |
| `nokymac inspect [--json] [--with-docs] <file.nk>` | Emit AI-First contract header (0 body/comments by default for prompt-injection immunity; `--with-docs` includes `///`) |
| `nokymac run [--ir] [--max-steps N] [--max-alloc N] <file.nk>` | Execute on `BytecodeVm` (or `--ir`) with optional CPU/memory quotas |
| `nokymac disasm <file.nk>` | Deterministic bytecode & Perceus (`PERCEUS_DUP`/`DROP`/`MOVE_VAR`) listing |
| `nokymac doc [--out <dir>] [<path>]` | Compile-check all `///` `.nk` doctests and generate HTML API Portal, OpenAPI 3.1 (`components.schemas`), Markdown refs, `llms.txt`, `llms-full.txt`, and `llm_training_examples.jsonl` |
| `nokymac mcp` | Start official **MCP JSON-RPC 2.0 server** over `stdio` |

---

## 2. AI-First Introspection (`nokymac inspect --json`)

Designed so millions of LLM agents can audit third-party `.nk` modules using **10x fewer tokens** and with **immunity to prompt-injection hidden inside comments or function bodies** (prose `///` comments are omitted unless `--with-docs` is explicitly requested):

```json
{
  "capabilities_minted": ["ConfigCap", "EnvCap", "MongoCap", "NetCap", "PgCap"],
  "capabilities_required": ["HttpReply"],
  "file": "demo/pet_shop/server.nk",
  "functions": [...],
  "implementations": [...],
  "interfaces": [...],
  "pure_computation": false,
  "types": [...]
}
```
- **`pure_computation: true`** guarantees mathematically that the module neither accepts nor mints any external I/O capability (`FsCap`, `NetCap`, `EnvCap`, `ConfigCap`, `PgCap`, `MongoCap`, `KvStore`, `QueueCap`, `SftpCap`, `EmailCap`). Immutable in-memory `JsonDoc` trees preserve `pure_computation: true`.

---

## 3. Native MCP Server (`nokymac mcp` — JSON-RPC 2.0 `stdio`)

Connect any MCP-compatible agent host (Claude Desktop, Gemini, Cursor, custom orchestrators):

```json
{
  "mcpServers": {
    "nokymac": {
      "command": "nokymac",
      "args": ["mcp"]
    }
  }
}
```

### Exposed MCP Tools (`tools/list` & `tools/call`)
1. **`nokyma_check`** (`{ "path"?: string, "source"?: string }`): static validation returning `Diagnostic` JSON (`ok`, `phase`, `file`, `line`, `column`, `message`, `snippet`).
2. **`nokyma_inspect`** (`{ "path"?: string, "source"?: string }`): returns the safe `ModuleManifest` JSON (interfaces, contracts, refined types, capability profile, zero comment prose).
3. **`nokyma_run`** (`{ "path"?: string, "source"?: string, "max_steps"?: integer, "max_alloc"?: integer }`): executes `main` in `BytecodeVm` with **mandatory safety quotas** (default `max_steps = 100000`, `max_alloc = 65536`) returning `result` and Perceus `MemoryStats`.
4. **`nokyma_disasm`** (`{ "path"?: string, "source"?: string }`): returns bytecode + Perceus disassembly.
