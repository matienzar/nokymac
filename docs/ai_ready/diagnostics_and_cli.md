# Nokyma CLI & Machine-Readable Diagnostics (`v1.0` — AI-Ready)

This document defines the exact CLI interface and JSON diagnostic contract of `nokymac` for autonomous AI agent loops, editors, and CI pipelines.

---

## 1. CLI Commands & Exit Codes

| Command | Purpose | Exit Code `0` | Exit Code `1` |
| :--- | :--- | :--- | :--- |
| `nokymac check <file.nk>` | Validate imports, syntax, types, linearity, exhaustiveness, Share-Nothing | Human `✅` message (stdout) | Human `❌` diagnostic with snippet (stderr) |
| `nokymac check --json <file.nk>` | Machine-readable validation for LLMs/CI | JSON object with `"ok":true` (stdout) | JSON object with `"ok":false` (stdout) |
| `nokymac run <file.nk>` | Compile to bytecode & run on **Bytecode VM v1.0** | Program output + `>> RESULTADO FINAL:` | Runtime/contract panic (stderr) |
| `nokymac run --ir <file.nk>` | Run on **Reference IR VM** (verbose Perceus/contract logs) | Trace + `>> RESULTADO FINAL:` | Runtime/contract panic (stderr) |
| `nokymac disasm <file.nk>` | Print deterministic bytecode disassembly | Listing of all `fn`/`task` opcodes | Compilation error (stderr) |

Flags (`--json`, `--ir`) may appear either before or after `<file.nk>`.

---

## 2. JSON Schema (`nokymac check --json`)

Defined in `src/diagnostics.rs`. Always emits a single valid JSON object on stdout:

```json
{
  "ok": false,
  "phase": "io | module | lex | parse | typecheck | ok",
  "file": "path/to/file.nk",
  "message": "Human-readable error explanation",
  "line": 12,
  "column": 5,
  "snippet": "    return \"wrong_type\""
}
```

### Field Reference
- `ok` (`boolean`): `true` if static analysis passed, `false` otherwise.
- `phase` (`string`): Exact compiler phase that failed:
  - `"io"`: File not found or unreadable.
  - `"module"`: Circular `import` cycle detected.
  - `"lex"`: Unknown token (most commonly stray `;`, `&&`, `||`, `!`).
  - `"parse"`: Syntax error (unexpected token, missing `}` / `)` / `=>`).
  - `"typecheck"`: Type mismatch, immutability violation, non-exhaustive `match`, `use-after-move`, `borrow → unique`, or Share-Nothing violation.
  - `"ok"`: Validation succeeded.
- `file` (`string`): File path where the error occurred (for `io`/`module`/`lex`/`parse`, exact imported file path).
- `message` (`string`): Concrete reason for failure.
- `line` (`integer | null`): 1-based line number (`null` when `ok: true` or no source span applies).
- `column` (`integer | null`): 1-based Unicode character column (`null` when unavailable).
- `snippet` (`string | null`): Raw source line containing the error.

---

## 3. Example Payloads

### Success
```json
{"ok":true,"phase":"ok","file":"demo/modular_app/main.nk","message":"Análisis superado. Módulos, tipos, memoria lineal, concurrencia y contratos validados.","line":null,"column":null,"snippet":null}
```

### Failure
```json
{"ok":false,"phase":"typecheck","file":"demo/bad.nk","message":"Tipo de retorno incompatible: se esperaba Simple { qualifier: None, name: \"Int\", generics: [] }, se encontró Simple { qualifier: None, name: \"String\", generics: [] }","line":2,"column":5,"snippet":"    return \"mal\""}
```

---

## 4. Autonomous Agent Repair Loop

```text
LOOP:
  1. output = exec("cargo run --quiet -- check --json <entry.nk>")
  2. diag   = parse_json(output)
  3. IF diag.ok == true:
       run("cargo run --quiet -- run <entry.nk>")
       STOP (verify runtime contracts passed)
  4. ELSE:
       inspect (diag.phase, diag.file, diag.line, diag.column, diag.message, diag.snippet)
       patch ONLY the offending expression/declaration using system_prompt.md & memory_rules.md
       GOTO LOOP
```

### Inspecting Perceus & Bytecode Optimizations
When debugging ownership, memory stats, or control-flow lowering, run:
```bash
cargo run --quiet -- disasm <entry.nk>
```
Key opcodes to verify:
- `PERCEUS_DUP <var>` / `PERCEUS_DROP <var>` / `MOVE_VAR <var>` — deterministic memory ops.
- `ASSERT "<msg>"` — injected `requires`, `ensures`, and refined type (`where`) checks.
- `TRY_MATCH` / `END_MATCH_ARM` — pattern matching with binding restoration.
- `ENTER_SYNC` / `SPAWN` / `EXIT_SYNC` — structured Share-Nothing concurrency.
