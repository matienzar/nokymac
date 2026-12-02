# Documentación de API Autogenerada (`nokymac doc`)

Esta carpeta es generada de forma determinista por el propio compilador **`nokymac doc`** y publicada automáticamente mediante GitHub Actions.

## Artefactos Incluidos

- [`index.html`](index.html) — Portal interactivo HTML (GitHub Pages) con buscador en tiempo real de primitivas, contratos, documentación `///` y rutas REST.
- [`openapi.json`](openapi.json) — Especificación **OpenAPI 3.1.0** con `components.schemas` tipados autodescubiertos desde el AST (7 endpoints).
- [`stdlib_reference.md`](stdlib_reference.md) — Referencia completa de la librería estándar (121 primitivas, capacidades Zero-Trust y tipos lineales Perceus).
- [`modules_reference.md`](modules_reference.md) — Manifiestos de contratos Liskov, comentarios `///` y 4 doctests compilados en 19 módulos `.nk`.

## Regeneración Local

```bash
cargo run -- doc --out docs/api demo
```
