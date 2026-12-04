# Paquetes Firmados Multi-Agente (`Ed25519` + Hash Canónico AST + `nokyma.policy.json`)

Demostración ejecutable del registro criptográfico Zero-Trust de paquetes Nokyma (**Hito 4.3**), pensado para que millones de agentes IA importen librerías de terceros con garantías matemáticas contra ataques *supply-chain*:

1. **Firma Asimétrica `Ed25519` (RFC 8032) sin Secretos Compartidos:** el autor firma [`vendor/pure_pricing/nokyma.pkg.json`](vendor/pure_pricing/nokyma.pkg.json) con su semilla privada; los consumidores verifican usando únicamente `pubkey`.
2. **Hash Canónico del AST (`ast_sha256`):** calculado sobre el árbol sintáctico normalizado (inmune a comentarios `//`, `///` o cambios de formato, pero sensible a cualquier cambio semántico en código o contratos).
3. **Techo Declarativo de Capacidades (`nokyma.policy.json`):** antes de compilar [`app/main.nk`](app/main.nk), [`frontend::loader`](../../src/frontend/loader.rs) verifica que cada `import` externo cumpla su `pubkey` y su techo `allow_caps` (`["PURE_COMPUTATION"]` bloquea en tiempo de carga cualquier intento de abrir red, disco o variables de entorno).

## Comandos Ejecutables

```bash
# 1. Verificar el paquete externo directamente
cargo run -- pkg verify demo/signed_packages/vendor/pure_pricing/lib.nk \
  --pubkey c853ad0f0cd2b619aea92ceec4fd56a24d6499d584ce79257e45cfd8139b60a7 \
  --allow-caps PURE_COMPUTATION

# 2. Ejecutar la aplicación (aplica automáticamente app/nokyma.policy.json)
cargo run -- run demo/signed_packages/app/main.nk

# 3. Compilar la aplicación auditada a binario nativo ELF (-O3)
cargo run -- build --native -o /tmp/cotizador_seguro demo/signed_packages/app/main.nk
/tmp/cotizador_seguro
```
