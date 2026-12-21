# RepoPulso

Radar público en español. Toda la lógica del producto es Rust; HTML y CSS no contienen JavaScript propio. Cloudflare ejecuta el artefacto WASM mediante el adaptador generado por worker-rs. D1 guarda las ediciones; seguimiento local mediante cookie.

- /api/edition?dia=AAAA-MM-DD: edición JSON (zona Quito).
- /feed.xml: RSS; no recolecta correos.
- /?repo=https://github.com/org/repo#comparar: comparación temática de solo lectura.
- /healthz: salud del proceso.
- GitHub, GitLab y Codeberg se consultan con APIs públicas y límites de muestra; el estado de cada fuente queda visible. Los lanzamientos se limitan a tres proyectos seleccionados. Un resultado vacío no equivale a cobertura completa.
- No ejecuta código externo. Un puntaje alto no es aprobación de seguridad, legal o de integración.

Pruebas: `cargo test` y `cargo check --target wasm32-unknown-unknown`. Compilación: `worker-build --release --no-opt`. Configurar D1 y aplicar `drizzle/0000_editions.sql` con el proveedor de despliegue. En entornos sin Cron nativo, una tarea diaria puede solicitar la edición cerrada mediante /api/edition?dia=... para actualizarla.
