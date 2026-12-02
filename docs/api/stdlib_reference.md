# Referencia Completa de la Librería Estándar (`nokymac stdlib`)

> Documento autogenerado directamente desde la tabla de símbolos del compilador (`nokymac doc`).

## 1. Capacidades y Recursos Lineales Opacos

| Tipo Opaco | Rol de Seguridad / Memoria |
| :--- | :--- |
| `FsCap` | Capacidad de sistema de ficheros confinada a un directorio raíz canónico. |
| `NetCap` | Capacidad de red confinada a una lista blanca explícita de `host:puerto`. |
| `EnvCap` | Capacidad de lectura de variables de entorno restringida por lista blanca. |
| `ConfigCap` | Recurso nativo gestionado por el runtime. |
| `Matrix` | Matriz 2D contigua `f64` con reutilización de buffer in-place Perceus. |
| `KvStore` | Almacén clave-valor transaccional en memoria. |
| `KvTx` | Transacción lineal en memoria (`unique KvTx`) con `ROLLBACK` automático en `Drop`. |
| `HttpListener` | Socket servidor HTTP/1.1 activo autorizado por `NetCap`. |
| `HttpReply` | Token lineal de respuesta HTTP (`unique HttpReply`) con auto-500 en `Drop`. |
| `QueueCap` | Cola transaccional multi-agente con soporte integrado de Dead-Letter Queue. |
| `QueueMsg` | Lease lineal de mensaje (`unique QueueMsg`) con reencolado automático en `Drop`. |
| `SftpCap` | Cliente SFTP confinado con verificación criptográfica lateral `.sha256`. |
| `EmailCap` | Pasarela de correo anti-exfiltración con dominios destinatarios restringidos. |
| `PgCap` | Capacidad de conexión autenticada (SCRAM-SHA-256) a PostgreSQL v3.0. |
| `PgTx` | Transacción SQL lineal (`unique PgTx`) con `ROLLBACK` automático en `PERCEUS_DROP`. |
| `MongoCap` | Capacidad de proyección y lectura CQRS sobre MongoDB (`OP_MSG` + `BSON`). |

## 2. Tipos Suma Predeclarados (ADTs sin Excepciones)

- **`EnvelopeResult`** = `Verified(String, Int, String) | Rejected(String)`
- **`HttpResult`** = `HttpOk(Int, String) | HttpErr(String)`
- **`HttpInbound`** = `HttpReq(String, String, String, String, unique HttpReply)`
- **`QueueLease`** = `QueueItem(unique QueueMsg) | QueueEmpty`

## 3. Catálogo de Primitivas por Dominio

### Capacidades Zero-Trust (`FsCap`, `NetCap`, `EnvCap`)

Modelo de capacidades de objeto sin autoridad ambiental: ningún módulo puede abrir ficheros, sockets ni leer variables de entorno sin recibir la capacidad explícita.

| Primitiva | Firma Estática | Semántica Lineal / Perceus |
| :--- | :--- | :--- |
| `fs_sandbox` | `fn fs_sandbox(String) -> FsCap` | Valor puro / inmutable |
| `fs_narrow` | `fn fs_narrow(borrow FsCap, String) -> FsCap` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `fs_readonly` | `fn fs_readonly(borrow FsCap) -> FsCap` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `fs_is_readonly` | `fn fs_is_readonly(borrow FsCap) -> Bool` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `net_sandbox` | `fn net_sandbox(List[String]) -> NetCap` | Valor puro / inmutable |
| `net_narrow` | `fn net_narrow(borrow NetCap, List[String]) -> NetCap` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `net_allows` | `fn net_allows(borrow NetCap, String) -> Bool` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `env_sandbox` | `fn env_sandbox(List[String]) -> EnvCap` | Valor puro / inmutable |
| `env_get_or` | `fn env_get_or(borrow EnvCap, String, String) -> String` | Préstamo (`borrow` — sin transferencia de propiedad) |

### Configuración Multi-Stage CI/CD (`ConfigCap`)

Fusión jerárquica determinista (`default.json` + `<stage>.json` + overrides `EnvCap`) con validación estricta de esquema entre stages CI/CD (`dev`, `staging`, `prod`).

| Primitiva | Firma Estática | Semántica Lineal / Perceus |
| :--- | :--- | :--- |
| `config_load` | `fn config_load(borrow FsCap, borrow EnvCap, String) -> ConfigCap` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `config_stage` | `fn config_stage(borrow ConfigCap) -> String` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `config_has` | `fn config_has(borrow ConfigCap, String) -> Bool` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `config_str` | `fn config_str(borrow ConfigCap, String) -> String` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `config_int` | `fn config_int(borrow ConfigCap, String) -> Int` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `config_float` | `fn config_float(borrow ConfigCap, String) -> Float` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `config_bool` | `fn config_bool(borrow ConfigCap, String) -> Bool` | Préstamo (`borrow` — sin transferencia de propiedad) |

### Criptografía e Integridad Multi-Agente (FIPS 180-4 / RFC 2104)

Primitivas criptográficas deterministas en Rust puro para autenticación en tiempo constante y sobres firmados anti-replay entre agentes.

| Primitiva | Firma Estática | Semántica Lineal / Perceus |
| :--- | :--- | :--- |
| `sha256` | `fn sha256(String) -> String` | Valor puro / inmutable |
| `hmac_sha256` | `fn hmac_sha256(String, String) -> String` | Valor puro / inmutable |
| `constant_time_eq` | `fn constant_time_eq(String, String) -> Bool` | Valor puro / inmutable |
| `seal_envelope` | `fn seal_envelope(String, String, Int, String) -> String` | Valor puro / inmutable |
| `verify_envelope` | `fn verify_envelope(String, String, Int) -> EnvelopeResult` | Valor puro / inmutable |

### PostgreSQL v3.0 & Outbox Lineal (`PgCap` / `unique PgTx`)

Driver nativo sobre protocolo binario PostgreSQL v3.0 con autenticación SCRAM-SHA-256, consultas parametrizadas anti-SQLi ($1..$n) y ROLLBACK automático cuando Perceus libera `unique PgTx` sin `pg_commit`.

| Primitiva | Firma Estática | Semántica Lineal / Perceus |
| :--- | :--- | :--- |
| `pg_connect` | `fn pg_connect(borrow NetCap, String, String, String, String) -> PgCap` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `pg_exec` | `fn pg_exec(borrow PgCap, String, List[String]) -> Int` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `pg_query_json` | `fn pg_query_json(borrow PgCap, String, List[String]) -> String` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `pg_begin` | `fn pg_begin(borrow PgCap) -> unique PgTx` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `pg_tx_exec` | `fn pg_tx_exec(unique PgTx, String, List[String]) -> unique PgTx` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `pg_tx_query_json` | `fn pg_tx_query_json(borrow PgTx, String, List[String]) -> String` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `pg_commit` | `fn pg_commit(unique PgTx) -> Bool` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `pg_rollback` | `fn pg_rollback(unique PgTx) -> Bool` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |

### MongoDB 7 CQRS Read Model (`MongoCap` / `OP_MSG` + `BSON`)

Driver nativo BSON + OP_MSG (opCode 2013) confinado por `NetCap` para proyecciones de lectura CQRS idempotentes (`_id` upsert).

| Primitiva | Firma Estática | Semántica Lineal / Perceus |
| :--- | :--- | :--- |
| `mongo_connect` | `fn mongo_connect(borrow NetCap, String, String) -> MongoCap` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `mongo_upsert_doc` | `fn mongo_upsert_doc(borrow MongoCap, String, String, String) -> Bool` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `mongo_find_one` | `fn mongo_find_one(borrow MongoCap, String, String) -> String` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `mongo_find_all` | `fn mongo_find_all(borrow MongoCap, String, String) -> String` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `mongo_delete_one` | `fn mongo_delete_one(borrow MongoCap, String, String) -> Bool` | Préstamo (`borrow` — sin transferencia de propiedad) |

### Servidor y Cliente HTTP/1.1 REST (`NetCap` / `unique HttpReply`)

Sockets TCP reales confinados por `NetCap`. `unique HttpReply` garantiza envío automático de HTTP 500 en `Drop` si un handler aborta sin responder.

| Primitiva | Firma Estática | Semántica Lineal / Perceus |
| :--- | :--- | :--- |
| `http_json` | `fn http_json(reply: unique HttpReply, status: Int, payload: Struct | List[Struct]) -> Unit` | Lineal + Polimórfica (`unique` consumido, serializa `struct` a JSON canónico y genera schema OpenAPI 3.1) |
| `http_listen` | `fn http_listen(borrow NetCap, String) -> HttpListener` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `http_listener_addr` | `fn http_listener_addr(borrow HttpListener) -> String` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `http_accept_once` | `fn http_accept_once(borrow HttpListener) -> HttpInbound` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `http_respond` | `fn http_respond(unique HttpReply, Int, String) -> Bool` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `http_get` | `fn http_get(borrow NetCap, String) -> HttpResult` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `http_post_json` | `fn http_post_json(borrow NetCap, String, String, String) -> HttpResult` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `http_put_json` | `fn http_put_json(borrow NetCap, String, String, String) -> HttpResult` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `http_delete` | `fn http_delete(borrow NetCap, String, String) -> HttpResult` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `http_request` | `fn http_request(borrow NetCap, String, String, String, String) -> HttpResult` | Préstamo (`borrow` — sin transferencia de propiedad) |

### JSON Canónico Determinista (RFC 8259)

Serialización con claves ordenadas lexicográficamente (`BTreeMap`) e inspección tipada de objetos y arrays JSON.

| Primitiva | Firma Estática | Semántica Lineal / Perceus |
| :--- | :--- | :--- |
| `json_valid` | `fn json_valid(String) -> Bool` | Valor puro / inmutable |
| `json_canonicalize` | `fn json_canonicalize(String) -> String` | Valor puro / inmutable |
| `json_has_key` | `fn json_has_key(String, String) -> Bool` | Valor puro / inmutable |
| `json_get_str` | `fn json_get_str(String, String) -> String` | Valor puro / inmutable |
| `json_get_int` | `fn json_get_int(String, String) -> Int` | Valor puro / inmutable |
| `json_get_float` | `fn json_get_float(String, String) -> Float` | Valor puro / inmutable |
| `json_get_bool` | `fn json_get_bool(String, String) -> Bool` | Valor puro / inmutable |
| `json_array_len` | `fn json_array_len(String) -> Int` | Valor puro / inmutable |
| `json_array_get` | `fn json_array_get(String, Int) -> String` | Valor puro / inmutable |

### Sistema de Ficheros Atómico Confinado (`FsCap`)

Lectura y escritura atómica (`tmp + rename`) resistente a path traversal (`..`) y escapes por enlaces simbólicos.

| Primitiva | Firma Estática | Semántica Lineal / Perceus |
| :--- | :--- | :--- |
| `fs_write_text` | `fn fs_write_text(borrow FsCap, String, String) -> Bool` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `fs_append_text` | `fn fs_append_text(borrow FsCap, String, String) -> Bool` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `fs_read_text` | `fn fs_read_text(borrow FsCap, String) -> String` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `fs_exists` | `fn fs_exists(borrow FsCap, String) -> Bool` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `fs_delete` | `fn fs_delete(borrow FsCap, String) -> Bool` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `fs_list_dir` | `fn fs_list_dir(borrow FsCap, String) -> List[String]` | Préstamo (`borrow` — sin transferencia de propiedad) |

### Almacén Transaccional en Memoria (`KvStore` / `unique KvTx`)

Transacciones ACID en memoria con reversión automática en `PERCEUS_DROP` y snapshots verificados sobre `FsCap`.

| Primitiva | Firma Estática | Semántica Lineal / Perceus |
| :--- | :--- | :--- |
| `kv_open` | `fn kv_open() -> KvStore` | Valor puro / inmutable |
| `kv_get` | `fn kv_get(borrow KvStore, String) -> String` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `kv_has` | `fn kv_has(borrow KvStore, String) -> Bool` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `kv_len` | `fn kv_len(borrow KvStore) -> Int` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `kv_commit_count` | `fn kv_commit_count(borrow KvStore) -> Int` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `kv_rollback_count` | `fn kv_rollback_count(borrow KvStore) -> Int` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `kv_begin` | `fn kv_begin(borrow KvStore) -> unique KvTx` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `kv_tx_put` | `fn kv_tx_put(unique KvTx, String, String) -> unique KvTx` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `kv_tx_delete` | `fn kv_tx_delete(unique KvTx, String) -> unique KvTx` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `kv_commit` | `fn kv_commit(unique KvTx) -> Bool` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `kv_rollback` | `fn kv_rollback(unique KvTx) -> Bool` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `kv_save_snapshot` | `fn kv_save_snapshot(borrow KvStore, borrow FsCap, String) -> Bool` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `kv_load_snapshot` | `fn kv_load_snapshot(borrow FsCap, String) -> KvStore` | Préstamo (`borrow` — sin transferencia de propiedad) |

### Colas Multi-Agente con Ack/Nack en Drop + DLQ (`QueueCap`)

Mensajería con lease lineal `unique QueueMsg`: un fallo antes de `queue_ack` reencola automáticamente hasta derivar a la Dead-Letter Queue.

| Primitiva | Firma Estática | Semántica Lineal / Perceus |
| :--- | :--- | :--- |
| `queue_open` | `fn queue_open(Int) -> QueueCap` | Valor puro / inmutable |
| `queue_push` | `fn queue_push(borrow QueueCap, String) -> Bool` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `queue_lease` | `fn queue_lease(borrow QueueCap) -> QueueLease` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `queue_msg_body` | `fn queue_msg_body(borrow QueueMsg) -> String` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `queue_msg_attempts` | `fn queue_msg_attempts(borrow QueueMsg) -> Int` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `queue_ack` | `fn queue_ack(unique QueueMsg) -> Bool` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `queue_nack` | `fn queue_nack(unique QueueMsg) -> Bool` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `queue_len` | `fn queue_len(borrow QueueCap) -> Int` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `queue_dlq_len` | `fn queue_dlq_len(borrow QueueCap) -> Int` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `queue_acked_count` | `fn queue_acked_count(borrow QueueCap) -> Int` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `queue_requeued_count` | `fn queue_requeued_count(borrow QueueCap) -> Int` | Préstamo (`borrow` — sin transferencia de propiedad) |

### Protocolos Empresariales Seguros (`SftpCap` / `EmailCap`)

Transferencia con verificación SHA-256 sidecar y pasarela SMTP con lista blanca estricta de dominios anti-exfiltración.

| Primitiva | Firma Estática | Semántica Lineal / Perceus |
| :--- | :--- | :--- |
| `sftp_connect` | `fn sftp_connect(borrow NetCap, String, borrow FsCap) -> SftpCap` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `sftp_put` | `fn sftp_put(borrow SftpCap, String, String) -> Bool` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `sftp_get` | `fn sftp_get(borrow SftpCap, String) -> String` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `sftp_list` | `fn sftp_list(borrow SftpCap, String) -> List[String]` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `email_sandbox` | `fn email_sandbox(borrow NetCap, String, List[String], borrow FsCap) -> EmailCap` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `email_send` | `fn email_send(borrow EmailCap, String, String, String) -> Bool` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `email_sent_count` | `fn email_sent_count(borrow EmailCap) -> Int` | Préstamo (`borrow` — sin transferencia de propiedad) |

### Motor Matricial 2D Contiguo + Perceus Zero-Copy (`unique Matrix`)

Álgebra lineal 2D sobre buffers `f64` contiguos con mutación in-place cuando `Arc::strong_count == 1`.

| Primitiva | Firma Estática | Semántica Lineal / Perceus |
| :--- | :--- | :--- |
| `matrix_zeros` | `fn matrix_zeros(Int, Int) -> unique Matrix` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `matrix_fill` | `fn matrix_fill(Int, Int, Float) -> unique Matrix` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `matrix_identity` | `fn matrix_identity(Int) -> unique Matrix` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `matrix_from_list` | `fn matrix_from_list(Int, Int, List[Float]) -> unique Matrix` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `matrix_to_list` | `fn matrix_to_list(borrow Matrix) -> List[Float]` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `matrix_rows` | `fn matrix_rows(borrow Matrix) -> Int` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `matrix_cols` | `fn matrix_cols(borrow Matrix) -> Int` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `matrix_get` | `fn matrix_get(borrow Matrix, Int, Int) -> Float` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `matrix_set` | `fn matrix_set(unique Matrix, Int, Int, Float) -> unique Matrix` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `matrix_scale` | `fn matrix_scale(unique Matrix, Float) -> unique Matrix` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `matrix_relu` | `fn matrix_relu(unique Matrix) -> unique Matrix` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `matrix_add` | `fn matrix_add(unique Matrix, borrow Matrix) -> unique Matrix` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `matrix_sub` | `fn matrix_sub(unique Matrix, borrow Matrix) -> unique Matrix` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `matrix_hadamard` | `fn matrix_hadamard(unique Matrix, borrow Matrix) -> unique Matrix` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `matrix_matmul` | `fn matrix_matmul(borrow Matrix, borrow Matrix) -> unique Matrix` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `matrix_transpose` | `fn matrix_transpose(borrow Matrix) -> unique Matrix` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `matrix_sum` | `fn matrix_sum(borrow Matrix) -> Float` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `matrix_dot` | `fn matrix_dot(borrow Matrix, borrow Matrix) -> Float` | Préstamo (`borrow` — sin transferencia de propiedad) |

### Primitivas Base, Strings y Concurrencia

Funciones polimórficas, manipulación de cadenas para enrutamiento y canales Share-Nothing.

| Primitiva | Firma Estática | Semántica Lineal / Perceus |
| :--- | :--- | :--- |
| `recv` | `fn recv(ch: Channel[T]) -> T` | Recepción bloqueante tipada |
| `send` | `fn send(ch: Channel[T], unique msg: T) -> Unit` | Transfiere propiedad al canal |
| `channel` | `fn channel[T]() -> Channel[T]` | Canal Share-Nothing entre tasks |
| `to_float` | `fn to_float(val: Int | Float | String) -> Float` | Conversión explícita |
| `to_int` | `fn to_int(val: Int | Float | Bool | String) -> Int` | Conversión explícita |
| `json_stringify` | `fn json_stringify(val: T) -> String` | JSON canónico determinista |
| `to_string` | `fn to_string(val: T) -> String` | Polimórfica |
| `print` | `fn print(val: T) -> Unit` | Polimórfica |
| `normalize` | `fn normalize(unique Tensor) -> unique Tensor` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `compute` | `fn compute(unique Tensor, Int) -> unique Tensor` | Lineal (`unique` — movido/consumido o `Drop` automático Perceus) |
| `calculate_metrics` | `fn calculate_metrics(borrow Tensor) -> Unit` | Préstamo (`borrow` — sin transferencia de propiedad) |
| `str_starts_with` | `fn str_starts_with(String, String) -> Bool` | Valor puro / inmutable |
| `str_slice` | `fn str_slice(String, Int, Int) -> String` | Valor puro / inmutable |

