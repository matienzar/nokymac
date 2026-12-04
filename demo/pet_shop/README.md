# PetShop Full-Stack CRUD — PostgreSQL 16 + Transactional Outbox + MongoDB 7 CQRS

Caso real de referencia empresarial escrito 100% en **Nokyma (`.nk`)**, demostrando cómo interactúan en un entorno contenedorizado (`Docker Compose`) los pilares de las Fases 1, 2 y 3 del lenguaje:
- **JSON de Pasada Única y Cero Re-Parseo (`JsonDoc` + `pg_query_doc`):** el cuerpo HTTP se parsea **una única vez** en la frontera (`json_parse(cuerpo)` -> `JsonDoc`), validando campos requeridos en memoria con `jdoc_has_all(doc, ["name", "category", "price"])` (`O(log K)`), mientras que el worker Outbox itera lotes SQL directamente en `O(N)` mediante `pg_query_doc` + `jdoc_at` sin serializar ni re-parsear texto.
- **Respuestas HTTP Tipadas sin Escapes (`http_json` + OpenAPI 3.1):** cero cadenas `"{\"error\":...}"` manuales; cada ruta responde con structs explícitos (`Mascota`, `ApiError`, `HealthStatus`, `OutboxFlushResult`, `DeletePetResult`) extraídos automáticamente a `components.schemas` en [`openapi.json`](../../docs/api/openapi.json).
- **Escritura Relacional (`Command Model` en PostgreSQL 16):** driver nativo sobre protocolo binario v3.0 con autenticación `SCRAM-SHA-256`, consultas parametrizadas anti-SQLi (`$1..$n`) y transacciones lineales **`unique PgTx`** con **`ROLLBACK` automático vía Perceus (`PERCEUS_DROP`)** en cualquier `return` temprano.
- **Patrón Transactional Outbox + MongoDB 7 CQRS:** la mutación de `pets` y la inserción en `outbox_events` ocurren en la **misma `unique PgTx`**, y `procesar_outbox_batch` proyecta idempotentemente (`_id` upsert sobre `OP_MSG` + `BSON`) hacia `pets_view`.
- **Configuración Empresarial Multi-Stage CI/CD (`ConfigCap`):** [`config/`](config/) define `default.json` + `{dev,staging,prod}.json` fusionados con secretos inyectados por `EnvCap` (`NOKYMA_CFG__*`) y verificados en CI con `nokymac check-config`.

---

## Arquitectura Modular

| Archivo | Rol y Perfil de Capacidades |
| :--- | :--- |
| [`domain.nk`](domain.nk) | Tipos refinados (`PrecioMascota`, `NombreMascota`), structs REST/OpenAPI e interfaces Liskov `CommandStorePets` (sobre `borrow JsonDoc`) y `QueryViewPets` (**`PURE_COMPUTATION`**). |
| [`create_pet.nk`](create_pet.nk) | Esquema SQL e implementación `RepoPostgresOutbox` con `unique PgTx`, `jdoc_has_all`/`jdoc_*` y `outbox_events`. |
| [`outbox_relay.nk`](outbox_relay.nk) | Relay `procesar_outbox_batch` en `O(N)` (`pg_query_doc` + `jdoc_at` -> `MongoCap`) e implementación `VistaMongoPets`. |
| [`handlers.nk`](handlers.nk) | Enrutador HTTP/1.1 REST vertical con `json_parse` único en el borde y respuestas tipadas `http_json`. |
| [`server.nk`](server.nk) | Punto de entrada multi-stage (`ConfigCap` + `EnvCap` + `FsCap`) listo para Docker/Kubernetes. |
| [`config/`](config/) | Parametrización por entorno CI/CD: `default.json`, `dev.json`, `staging.json` y `prod.json`. |
| [`e2e_verify.nk`](e2e_verify.nk) | Suite End-to-End automatizada (verifica CRUD, `401`, `400` + `ROLLBACK` Perceus y proyección CQRS). |

---

## Ejecución Rápida con Docker Compose y Validación de Configuración

Desde la raíz del repositorio:

```bash
# 0. Validar esquemas de configuración CI/CD en todos los stages
cargo run -- check-config demo/pet_shop/config dev
cargo run -- check-config demo/pet_shop/config staging
cargo run -- check-config demo/pet_shop/config prod

# 1. Construir imagen multi-stage non-root y levantar PostgreSQL 16 + MongoDB 7 + PetShop API (NOKYMA_STAGE=prod)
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
