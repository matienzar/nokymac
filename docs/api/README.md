# Documentación de API Autogenerada (`nokymac doc`)

Esta carpeta es generada de forma determinista por el propio compilador **`nokymac doc`** y publicada automáticamente mediante GitHub Actions.

## Artefactos Incluidos

- [`index.html`](index.html) — Portal interactivo HTML (GitHub Pages) con buscador en tiempo real de primitivas, contratos y rutas REST.
- [`openapi.json`](openapi.json) — Especificación **OpenAPI 3.1.0** autodescubierta desde el AST de `demo/pet_shop/` (7 endpoints).
- [`stdlib_reference.md`](stdlib_reference.md) — Referencia completa de la librería estándar (121 primitivas, capacidades Zero-Trust y tipos lineales Perceus).
- [`modules_reference.md`](modules_reference.md) — Manifiestos de contratos Liskov, tipos refinados y perfiles de capacidades de 19 módulos `.nk`.

## Regeneración Local

```bash
cargo run -- doc --out docs/api demo
```
