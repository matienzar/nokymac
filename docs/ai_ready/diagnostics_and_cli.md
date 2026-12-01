# Nokyma CLI, Introspection & Native MCP Server (`Fase 2` — AI-Ready)

This specification defines the CLI commands, JSON schemas, and **Model Context Protocol (MCP)** JSON-RPC 2.0 interface built into `nokymac`.

---

## 1. CLI Commands

| Command | Purpose |
| :--- | :--- |
| `nokymac check [--json] <file.nk>` | Validate imports, interfaces, types, linearity, exhaustiveness, Share-Nothing |
| `nokymac inspect [--json] <file.nk>` | Emit AI-First contract header (interfaces, contracts, capabilities; **0 body/comments**) |
| `nokymac run [--ir] [--max-steps N] [--max-alloc N] <file.nk>` | Execute on `BytecodeVm` (or `--ir`) with optional CPU/memory quotas |
| `nokymac disasm <file.nk>` | Deterministic bytecode & Perceus (`PERCEUS_DUP`/`DROP`/`MOVE_VAR`) listing |
| `nokymac doc [--out <dir>] [<path>]` | Auto-generate HTML API Portal, OpenAPI 3.1.0 JSON (`openapi.json`), and Stdlib/Module Markdown |
| `nokymac mcp` | Start official **MCP JSON-RPC 2.0 server** over `stdio` |

---

## 2. AI-First Introspection (`nokymac inspect --json`)

Designed so millions of LLM agents can audit third-party `.nk` modules using **10x fewer tokens** and with **immunity to prompt-injection hidden inside comments or function bodies**:

```json
{
  "capabilities_minted": ["NetCap", "QueueCap", "KvStore"],
  "capabilities_required": ["HttpListener", "KvStore", "QueueCap"],
  "file": "demo/multi_agent_mesh/main.nk",
  "functions": [...],
  "implementations": [...],
  "interfaces": [...],
  "pure_computation": false,
  "types": [...]
}
```
- **`pure_computation: true`** guarantees mathematically that the module neither accepts nor mints (`fs_sandbox`, `net_sandbox`, `kv_open`, `queue_open`, `sftp_connect`, `email_sandbox`) any external capability.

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
2. **`nokyma_inspect`** (`{ "path"?: string, "source"?: string }`): returns the `ModuleManifest` JSON (interfaces, contracts, refined types, capability profile).
3. **`nokyma_run`** (`{ "path"?: string, "source"?: string, "max_steps"?: integer, "max_alloc"?: integer }`): executes `main` in `BytecodeVm` with **mandatory safety quotas** (default `max_steps = 100000`, `max_alloc = 65536`) returning `result` and Perceus `MemoryStats` (`steps`, `moves`, `dups`, `drops`, `in_place_reuses`, `spawns`).
4. **`nokyma_disasm`** (`{ "path"?: string, "source"?: string }`): returns bytecode + Perceus disassembly.
