# Nokyma System Prompt & Stdlib Reference (`Fase 2` — AI-Ready)

Follow these exact rules when generating or refactoring Nokyma (`.nk`) programs.

---

## 1. Hard Syntax & Semantic Rules

1. **NO SEMICOLONS (`;`).** Statements are separated by newlines.
2. **String Escapes:** Standard `\"`, `\\`, `\n`, `\r`, `\t`, `\/` are unescaped by the lexer.
3. **Immutability by Default:** `let x = 1` is immutable; reassignment and `xs.push(v)` require `let mut`.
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
6. **Zero Ambient Authority (Capabilities):** Disk, network, queues, SFTP, and email require explicit capability handles (`FsCap`, `NetCap`, `QueueCap`, `SftpCap`, `EmailCap`).
7. **Perceus Linear RAII Resources (`unique KvTx`, `unique HttpReply`, `unique QueueMsg`):**
   - Must be consumed once (`kv_commit`/`kv_rollback`, `http_respond`, `queue_ack`/`queue_nack`) OR if dropped on an early `return`, Perceus `PERCEUS_DROP` triggers automatic rollback / HTTP 500 / message requeue!

---

## 2. Predeclared Platform Sum Types (ADTs)

Available globally without `import` (must be matched exhaustively with `match`):
- `EnvelopeResult`: `Verified(String, Int, String) | Rejected(String)` (`sender, seq, payload | reason`)
- `HttpResult`: `HttpOk(Int, String) | HttpErr(String)` (`status, body | error`)
- `HttpInbound`: `HttpReq(String, String, String, String, unique HttpReply)` (`method, path, token, body, reply`)
- `QueueLease`: `QueueItem(unique QueueMsg) | QueueEmpty`

---

## 3. Complete Stdlib Signature Reference

### Core & Channels
- `print(T) -> Unit`, `to_string(T) -> String`, `json_stringify(T) -> String`
- `to_int(Int|Float|Bool|String) -> Int`, `to_float(Float|Int|String) -> Float`
- `channel() -> Channel[T]`, `send(Channel[T], T) -> Unit`, `recv(Channel[T]) -> T`

### Capabilities & Multi-Agent Security (`HMAC-SHA256`)
- `fs_sandbox(String) -> FsCap`, `fs_narrow(borrow FsCap, String) -> FsCap`, `fs_readonly(borrow FsCap) -> FsCap`, `fs_is_readonly(borrow FsCap) -> Bool`
- `net_sandbox(List[String]) -> NetCap` (supports `"host:port"` and `"host:*"`), `net_narrow(borrow NetCap, List[String]) -> NetCap`, `net_allows(borrow NetCap, String) -> Bool`
- `sha256(String) -> String`, `hmac_sha256(String, String) -> String`, `constant_time_eq(String, String) -> Bool`
- `seal_envelope(secret: String, sender: String, seq: Int, payload: String) -> String` (`secret.length >= 8`)
- `verify_envelope(secret: String, raw: String, min_seq: Int) -> EnvelopeResult`

### 2D Contiguous `Matrix` (`f64` + Perceus In-Place Reuse)
- `matrix_zeros(Int, Int) -> unique Matrix`, `matrix_fill(Int, Int, Float) -> unique Matrix`, `matrix_identity(Int) -> unique Matrix`
- `matrix_from_list(Int, Int, List[Float]) -> unique Matrix`, `matrix_to_list(borrow Matrix) -> List[Float]`
- `matrix_rows(borrow Matrix) -> Int`, `matrix_cols(borrow Matrix) -> Int`, `m.length -> Int`, `matrix_get(borrow Matrix, Int, Int) -> Float`
- `matrix_set(unique Matrix, Int, Int, Float) -> unique Matrix`, `matrix_scale(unique Matrix, Float) -> unique Matrix`, `matrix_relu(unique Matrix) -> unique Matrix`
- `matrix_add(unique Matrix, borrow Matrix) -> unique Matrix`, `matrix_sub(...)`, `matrix_hadamard(...)`
- `matrix_matmul(borrow Matrix, borrow Matrix) -> unique Matrix`, `matrix_transpose(borrow Matrix) -> unique Matrix`, `matrix_sum(borrow Matrix) -> Float`, `matrix_dot(borrow Matrix, borrow Matrix) -> Float`

### Filesystem (`FsCap`), Canonical JSON & Linear `KvStore` / `KvTx`
- `fs_write_text(borrow FsCap, String, String) -> Bool`, `fs_append_text(...) -> Bool`, `fs_read_text(borrow FsCap, String) -> String`, `fs_exists(...) -> Bool`, `fs_delete(...) -> Bool`, `fs_list_dir(borrow FsCap, String) -> List[String]`
- `json_valid(String) -> Bool`, `json_canonicalize(String) -> String`, `json_has_key(String, String) -> Bool`, `json_get_str(String, String) -> String`, `json_get_int(...) -> Int`, `json_get_float(...) -> Float`, `json_get_bool(...) -> Bool`
- `kv_open() -> KvStore`, `kv_get(borrow KvStore, String) -> String`, `kv_has(...) -> Bool`, `kv_len(borrow KvStore) -> Int`, `kv_commit_count(...) -> Int`, `kv_rollback_count(...) -> Int`
- `kv_begin(borrow KvStore) -> unique KvTx`, `kv_tx_put(unique KvTx, String, String) -> unique KvTx`, `kv_tx_delete(unique KvTx, String) -> unique KvTx`, `kv_commit(unique KvTx) -> Bool`, `kv_rollback(unique KvTx) -> Bool`
- `kv_save_snapshot(borrow KvStore, borrow FsCap, String) -> Bool`, `kv_load_snapshot(borrow FsCap, String) -> KvStore`

### Exchange Protocols (`HTTP/1.1`, `QueueCap`, `SftpCap`, `EmailCap`)
- `http_listen(borrow NetCap, String) -> HttpListener`, `http_listener_addr(borrow HttpListener) -> String`, `http_accept_once(borrow HttpListener) -> HttpInbound`, `http_respond(unique HttpReply, Int, String) -> Bool`
- `http_get(borrow NetCap, String) -> HttpResult`, `http_post_json(borrow NetCap, String, String, String) -> HttpResult`
- `queue_open(max_attempts: Int) -> QueueCap`, `queue_push(borrow QueueCap, String) -> Bool`, `queue_lease(borrow QueueCap) -> QueueLease`, `queue_msg_body(borrow QueueMsg) -> String`, `queue_msg_attempts(borrow QueueMsg) -> Int`, `queue_ack(unique QueueMsg) -> Bool`, `queue_nack(unique QueueMsg) -> Bool`, `queue_len(...)`, `queue_dlq_len(...)`, `queue_acked_count(...)`, `queue_requeued_count(...)`
- `sftp_connect(borrow NetCap, String, borrow FsCap) -> SftpCap`, `sftp_put(borrow SftpCap, String, String) -> Bool`, `sftp_get(borrow SftpCap, String) -> String`, `sftp_list(borrow SftpCap, String) -> List[String]`
- `email_sandbox(borrow NetCap, String, List[String], borrow FsCap) -> EmailCap`, `email_send(borrow EmailCap, String, String, String) -> Bool`, `email_sent_count(borrow EmailCap) -> Int`
