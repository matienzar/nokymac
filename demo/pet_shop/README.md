# PetShop Full-Stack CRUD — PostgreSQL 16 + Transactional Outbox + MongoDB 7 CQRS

Caso real de referencia empresarial escrito 100% en **Nokyma (`.nk`)**, demostrando cómo interactúan en un entorno contenedorizado (`Docker Compose`) los pilares del lenguaje:
- **Escritura Relacional (`Command Model` en PostgreSQL 16):** driver nativo sobre protocolo binario v3.0 con autenticación `SCRAM-SHA-256`, consultas parametrizadas anti-SQLi (`$1..$n`) y transacciones lineales **`unique PgTx`**.
- **Rollback Automático vía Perceus (`PERCEUS_DROP`):** si cualquier invariante de dominio falla tras un `INSERT`/`UPDATE` intermedio y la función hace `return` temprano sin invocar `pg_commit(tx)`, el compilador inyecta `Drop(tx)` y el runtime envía `ROLLBACK` automático al servidor SQL.
- **Patrón Transactional Outbox (`outbox_events`):** la mutación de `pets` y la inserción del evento (`PET_UPSERTED` / `PET_DELETED`) ocurren en la **misma `unique PgTx`** (cero *dual-writes* inconsistentes).
- **Lectura Desacoplada CQRS (`Query Model` en MongoDB 7):** el worker `procesar_outbox_batch` proyecta de forma idempotente (`_id` upsert sobre `OP_MSG` + `BSON`) hacia la colección `pets_view` servida por `GET /pets` y `GET /pets/:id`.
- **Seguridad Zero-Trust:** confinado por `EnvCap`, `NetCap`, `PgCap`, `MongoCap` y validación `X-Nokyma-Token` en tiempo constante.

---

## Arquitectura Modular

| Archivo | Rol y Perfil de Capacidades |
| :--- | :--- |
| [`domain.nk`](domain.nk) | Tipos refinados (`PrecioMascota`, `NombreMascota`), entidad `Mascota` e interfaces Liskov `CommandStorePets` / `QueryViewPets` (**`PURE_COMPUTATION`**). |
| [`create_pet.nk`](create_pet.nk) | Esquema SQL e implementación `RepoPostgresOutbox` con `unique PgTx` + `outbox_events`. |
| [`outbox_relay.nk`](outbox_relay.nk) | Relay `procesar_outbox_batch` (PG -> Mongo) e implementación `VistaMongoPets` (`MongoCap`). |
| [`handlers.nk`](handlers.nk) | Enrutador HTTP/1.1 REST vertical (`GET /health`, `POST/GET/PUT/DELETE /pets`, `POST /outbox/flush`). |
| [`server.nk`](server.nk) | Punto de entrada de producción configurable por `EnvCap` para Docker/Kubernetes. |
| [`e2e_verify.nk`](e2e_verify.nk) | Suite End-to-End automatizada (verifica CRUD, `401`, `400` + `ROLLBACK` Perceus y proyección CQRS). |

---

## Ejecución Rápida con Docker Compose

Desde la raíz del repositorio:

```bash
# 1. Construir imagen multi-stage non-root y levantar PostgreSQL 16 + MongoDB 7 + PetShop API
docker compose up -d --build

# 2. Crear mascota (escribe en PostgreSQL + Outbox y proyecta a MongoDB CQRS)
curl -X POST http://127.0.0.1:8080/pets \
  -H "X-Nokyma-Token: nokyma-petshop-hmac-secret-2026" \
  -d '{"id":"pet-01","name":"Luna","category":"cat","price":120.5,"status":"available"}'

# 3. Consultar vista CQRS en MongoDB 7
curl http://127.0.0.1:8080/pets/pet-01
curl http://127.0.0.1:8080/pets

# 4. Actualizar y eliminar
curl -X PUT http://127.0.0.1:8080/pets/pet-01 \
  -H "X-Nokyma-Token: nokyma-petshop-hmac-secret-2026" \
  -d '{"name":"Luna Adoptada","category":"cat","price":150.0,"status":"adopted"}'

curl -X DELETE http://127.0.0.1:8080/pets/pet-01 \
  -H "X-Nokyma-Token: nokyma-petshop-hmac-secret-2026"
```

Para ejecutar la verificación End-to-End autónoma desde el compilador:

```bash
cargo run -- run demo/pet_shop/e2e_verify.nk
```
