# Nokyma System Prompt & Stdlib Reference (`Fase 3` — AI-Ready)

Follow these exact rules when generating or refactoring Nokyma (`.nk`) programs.

---

## 1. Hard Syntax & Semantic Rules

1. **NO SEMICOLONS (`;`).** Statements are separated by newlines.
2. **String Escapes & Doc-Comments (`///`):** Standard `\"`, `\\`, `\n`, `\r`, `\t`, `\/` are unescaped by the lexer. Attach `///` doc-comments above declarations; fenced ```` ```nokyma ```` blocks inside `///` are type-checked automatically by `nokymac doc`.
3. **Immutability & Wildcard Discard (`let _ =`):** `let x = 1` is immutable; reassignment and `xs.push(v)` require `let mut`. Use `let _ = expr` to discard non-linear return values; discarding a `unique` linear resource is a compile-time error.
4. **Refined Types Use Implicit `value`:** `type PositiveInt = Int where value > 0`.
5. **Interfaces & Implementations (`interface` / `impl`):**
   - Declare contracts with `Self`:
     ```nokyma
     interface Almacen {
         fn guardar(borrow self: Self, k: String, v: String) -> Bool
             requires k.length > 0
     }
     impl Almacen for MiStore {
         fn guardar(borrow self: Self, k: String, v: String) -> Bool { ... }
     }
     ```
   - Call via `instancia.metodo(...)`, `MiStore::metodo(instancia, ...)`, or `instancia |> MiStore::metodo(...)`.
   - Every `impl` inherits all `requires` and `ensures` contracts from its `interface`.
6. **Zero Ambient Authority (Capabilities):** Disk, network, environment, multi-stage config, databases, queues, SFTP, and email require explicit capability handles (`FsCap`, `NetCap`, `EnvCap`, `ConfigCap`, `PgCap`, `MongoCap`, `QueueCap`, `SftpCap`, `EmailCap`).
7. **Single-Pass JSON & Typed HTTP (`JsonDoc` + `http_json`):**
   - **NEVER** re-parse raw JSON strings multiple times (`json_has_key(s, ...)` in chains). Parse once with `match json_parse(raw) { JsonParseResult::JsonOk(doc) => ..., JsonParseResult::JsonInvalid(err) => ... }` and query `doc` in `O(log K)` / `O(1)` via `jdoc_has_all`, `jdoc_str`/`jdoc_str_or`, `jdoc_get`, `jdoc_at`.
   - Prefer `reply |> http_json(status, MiStruct { ... })` (`Unit`) over escaped strings so OpenAPI 3.1 `components.schemas` is 100% typed.
8. **Perceus Linear RAII Resources (`unique PgTx`, `unique KvTx`, `unique HttpReply`, `unique QueueMsg`):**
   - Must be consumed once (`pg_commit`/`pg_rollback`, `kv_commit`/`kv_rollback`, `http_json`/`http_respond`, `queue_ack`/`queue_nack`) OR if dropped on an early `return`, Perceus `PERCEUS_DROP` triggers automatic SQL `ROLLBACK` / KV rollback / HTTP 500 / message requeue!

---

## 2. Predeclared Platform Sum Types (ADTs)

Available globally without `import` (must be matched exhaustively with `match`):
- `JsonParseResult`: `JsonOk(JsonDoc) | JsonInvalid(String)` (`parsed_doc | error_reason`)
- `EnvelopeResult`: `Verified(String, Int, String) | Rejected(String)` (`sender, seq, payload | reason`)
- `HttpResult`: `HttpOk(Int, String) | HttpErr(String)` (`status, body | error`)
- `HttpInbound`: `HttpReq(String, String, String, String, unique HttpReply)` (`method, path, token, body, reply`)
- `QueueLease`: `QueueItem(unique QueueMsg) | QueueEmpty`

---

## 3. Complete Stdlib Signature Reference (141 Primitives)

### Core, Strings & Channels
- `print(T) -> Unit`, `to_string(T) -> String`, `json_stringify(T) -> String`
- `to_int(Int|Float|Bool|String) -> Int`, `to_float(Float|Int|String) -> Float`
- `str_starts_with(String, String) -> Bool`, `str_slice(String, Int, Int) -> String`
- `channel() -> Channel[T]`, `send(Channel[T], T) -> Unit`, `recv(Channel[T]) -> T`

### Capabilities, Multi-Stage CI/CD Config (`ConfigCap`) & Security (`HMAC-SHA256` / `Ed25519`)
- `fs_sandbox(String) -> FsCap`, `fs_narrow(borrow FsCap, String) -> FsCap`, `fs_readonly(borrow FsCap) -> FsCap`, `fs_is_readonly(borrow FsCap) -> Bool`
- `net_sandbox(List[String]) -> NetCap` (supports `"host:port"` and `"host:*"`), `net_narrow(borrow NetCap, List[String]) -> NetCap`, `net_allows(borrow NetCap, String) -> Bool`
- `env_sandbox(List[String]) -> EnvCap`, `env_get_or(borrow EnvCap, String, String) -> String`
- `config_load(borrow FsCap, borrow EnvCap, stage: String) -> ConfigCap` (`default.json` + `<stage>.json` + `NOKYMA_CFG__*`)
- `config_stage(borrow ConfigCap) -> String`, `config_has(borrow ConfigCap, path: String) -> Bool`, `config_str(borrow ConfigCap, path: String) -> String`, `config_int(...) -> Int`, `config_float(...) -> Float`, `config_bool(...) -> Bool`
- `sha256(String) -> String`, `hmac_sha256(String, String) -> String`, `constant_time_eq(String, String) -> Bool`
- `ed25519_public_key(seed_hex: String) -> String`, `ed25519_sign(seed_hex: String, msg: String) -> String`, `ed25519_verify(pub_hex: String, msg: String, sig_hex: String) -> Bool`
- `seal_envelope(secret: String, sender: String, seq: Int, payload: String) -> String` (`secret.length >= 8`)
- `verify_envelope(secret: String, raw: String, min_seq: Int) -> EnvelopeResult`

### Single-Pass `JsonDoc` Engine (`O(log K)` / `O(1)` Zero-Reparse) & Canonical JSON
- `json_parse(String) -> JsonParseResult` (`JsonOk(JsonDoc) | JsonInvalid(String)`)
- `jdoc_has(borrow JsonDoc, String) -> Bool`, `jdoc_has_all(borrow JsonDoc, List[String]) -> Bool`
- `jdoc_str(borrow JsonDoc, String) -> String`, `jdoc_str_or(borrow JsonDoc, String, String) -> String`
- `jdoc_int(borrow JsonDoc, String) -> Int`, `jdoc_int_or(borrow JsonDoc, String, Int) -> Int`
- `jdoc_float(borrow JsonDoc, String) -> Float`, `jdoc_float_or(borrow JsonDoc, String, Float) -> Float`
- `jdoc_bool(borrow JsonDoc, String) -> Bool`, `jdoc_bool_or(borrow JsonDoc, String, Bool) -> Bool`
- `jdoc_len(borrow JsonDoc) -> Int`, `jdoc_get(borrow JsonDoc, String) -> JsonDoc`, `jdoc_at(borrow JsonDoc, Int) -> JsonDoc`, `jdoc_to_json(borrow JsonDoc) -> String`
- Raw string helpers: `json_valid(String) -> Bool`, `json_canonicalize(String) -> String`, `json_has_key`, `json_get_str`, `json_get_int`, `json_get_float`, `json_get_bool`, `json_array_len`, `json_array_get`

### PostgreSQL v3.0 (`PgCap` / `unique PgTx`) & MongoDB CQRS (`MongoCap`)
- `pg_connect(borrow NetCap, endpoint: String, user: String, pass: String, db: String) -> PgCap`
- `pg_exec(borrow PgCap, sql: String, params: List[String]) -> Int`, **`pg_query_doc(borrow PgCap, sql: String, params: List[String]) -> JsonDoc`**, `pg_query_json(...) -> String`
- `pg_begin(borrow PgCap) -> unique PgTx`, `pg_tx_exec(unique PgTx, sql: String, params: List[String]) -> unique PgTx`, **`pg_tx_query_doc(borrow PgTx, sql: String, params: List[String]) -> JsonDoc`**, `pg_tx_query_json(...) -> String`
- `pg_commit(unique PgTx) -> Bool`, `pg_rollback(unique PgTx) -> Bool` (uncommitted `PgTx` auto-rolls back on `PERCEUS_DROP`!)
- `mongo_connect(borrow NetCap, endpoint: String, db: String) -> MongoCap`
- `mongo_upsert_doc(borrow MongoCap, collection: String, id: String, doc_json: String) -> Bool`
- `mongo_find_one(borrow MongoCap, collection: String, id: String) -> String`, `mongo_find_all(borrow MongoCap, collection: String, filter_json: String) -> String`, `mongo_delete_one(borrow MongoCap, collection: String, id: String) -> Bool`

### 2D Contiguous `Matrix` (`f64` + Perceus In-Place Reuse)
- `matrix_zeros(Int, Int) -> unique Matrix`, `matrix_fill(Int, Int, Float) -> unique Matrix`, `matrix_identity(Int) -> unique Matrix`
- `matrix_from_list(Int, Int, List[Float]) -> unique Matrix`, `matrix_to_list(borrow Matrix) -> List[Float]`
- `matrix_rows(borrow Matrix) -> Int`, `matrix_cols(borrow Matrix) -> Int`, `m.length -> Int`, `matrix_get(borrow Matrix, Int, Int) -> Float`
- `matrix_set(unique Matrix, Int, Int, Float) -> unique Matrix`, `matrix_scale(unique Matrix, Float) -> unique Matrix`, `matrix_relu(unique Matrix) -> unique Matrix`
- `matrix_add(unique Matrix, borrow Matrix) -> unique Matrix`, `matrix_sub(...)`, `matrix_hadamard(...)`
- `matrix_matmul(borrow Matrix, borrow Matrix) -> unique Matrix`, `matrix_transpose(borrow Matrix) -> unique Matrix`, `matrix_sum(borrow Matrix) -> Float`, `matrix_dot(borrow Matrix, borrow Matrix) -> Float`

### Filesystem (`FsCap`) & Linear `KvStore` / `KvTx`
- `fs_write_text(borrow FsCap, String, String) -> Bool`, `fs_append_text(...) -> Bool`, `fs_read_text(borrow FsCap, String) -> String`, `fs_exists(...) -> Bool`, `fs_delete(...) -> Bool`, `fs_list_dir(borrow FsCap, String) -> List[String]`
- `kv_open() -> KvStore`, `kv_get(borrow KvStore, String) -> String`, `kv_has(...) -> Bool`, `kv_len(borrow KvStore) -> Int`, `kv_commit_count(...) -> Int`, `kv_rollback_count(...) -> Int`
- `kv_begin(borrow KvStore) -> unique KvTx`, `kv_tx_put(unique KvTx, String, String) -> unique KvTx`, `kv_tx_delete(unique KvTx, String) -> unique KvTx`, `kv_commit(unique KvTx) -> Bool`, `kv_rollback(unique KvTx) -> Bool`
- `kv_save_snapshot(borrow KvStore, borrow FsCap, String) -> Bool`, `kv_load_snapshot(borrow FsCap, String) -> KvStore`

### Exchange Protocols (`HTTP/1.1` REST, `QueueCap`, `SftpCap`, `EmailCap`)
- `http_listen(borrow NetCap, String) -> HttpListener`, `http_listener_addr(borrow HttpListener) -> String`, `http_accept_once(borrow HttpListener) -> HttpInbound`
- **`http_json(unique HttpReply, Int, Struct | List[Struct]) -> Unit`** (preferred typed response + OpenAPI schema), `http_respond(unique HttpReply, Int, String) -> Bool`
- `http_get(borrow NetCap, String) -> HttpResult`, `http_post_json(borrow NetCap, String, String, String) -> HttpResult`, `http_put_json(borrow NetCap, String, String, String) -> HttpResult`, `http_delete(borrow NetCap, String, String) -> HttpResult`, `http_request(borrow NetCap, String, String, String, String) -> HttpResult`
- `queue_open(max_attempts: Int) -> QueueCap`, `queue_push(borrow QueueCap, String) -> Bool`, `queue_lease(borrow QueueCap) -> QueueLease`, `queue_msg_body(borrow QueueMsg) -> String`, `queue_msg_attempts(borrow QueueMsg) -> Int`, `queue_ack(unique QueueMsg) -> Bool`, `queue_nack(unique QueueMsg) -> Bool`, `queue_len(...)`, `queue_dlq_len(...)`, `queue_acked_count(...)`, `queue_requeued_count(...)`
- `sftp_connect(borrow NetCap, String, borrow FsCap) -> SftpCap`, `sftp_put(borrow SftpCap, String, String) -> Bool`, `sftp_get(borrow SftpCap, String) -> String`, `sftp_list(borrow SftpCap, String) -> List[String]`
- `email_sandbox(borrow NetCap, String, List[String], borrow FsCap) -> EmailCap`, `email_send(borrow EmailCap, String, String, String) -> Bool`, `email_sent_count(borrow EmailCap) -> Int`
