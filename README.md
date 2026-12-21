# RepoPulso

English-language public repository radar. Toda la lógica del producto es Rust; HTML y CSS no contienen JavaScript propio. Cloudflare ejecuta el artefacto WASM mediante el adaptador generado por worker-rs. D1 guarda las ediciones; seguimiento local mediante cookie.

- /api/edition?dia=AAAA-MM-DD: edición JSON (zona Quito).
- /feed.xml: RSS; no recolecta correos.
- /?repo=https://github.com/org/repo#comparar: comparación temática de solo lectura.
- /healthz: salud del proceso.
- GitHub, GitLab y Codeberg se consultan con APIs públicas y límites de muestra; el estado de cada fuente queda visible. Los lanzamientos se limitan a tres proyectos seleccionados. Un resultado vacío no equivale a cobertura completa.
- No ejecuta código externo. Un puntaje alto no es aprobación de seguridad, legal o de integración.

Pruebas: `cargo test` y `cargo check --target wasm32-unknown-unknown`. Compilación: `worker-build --release --no-opt`. Configurar D1 y aplicar `drizzle/0000_editions.sql` con el proveedor de despliegue. En entornos sin Cron nativo, una tarea diaria puede solicitar la edición cerrada mediante /api/edition?dia=... para actualizarla.

### Ranking views
- `/weekly`: rolling seven-day discovery shortlist, sortable by lifetime stars, observed gains, creation date, age, or discovery score.
- `/hall-of-fame`: curated established repositories. Release and activity dates are not interchangeable.
- `/api/rankings?scope=hall`: ranking JSON. Growth is null until comparable daily observations exist.
- The public interface is in English. Source descriptions may use their original language. The newsletter is not yet collecting subscriptions.

`/compare?a=PUBLIC_REPO_URL&b=PUBLIC_REPO_URL` shows public repository metadata side by side, with unique and shared topics and a license-review gate. It excludes self-comparisons and does not infer compatibility or fetch source code.

### Agent access

Connect a Streamable HTTP MCP client to https://repopulso.tiledbuffalo13.chatgpt.site/api/mcp.
See /agents and /.well-known/mcp.json for the read-only tool manifest. Agents can read
daily editions, compare public repositories and find first-party AliceLabs projects.
The first-party /projects page is separate from editorial rankings. Stars are optional
manual actions on GitHub. The radar does not install or run any repositories.

### Privacy and footer
All public HTML views share the AliceLabs LLC footer. Public policies are at
/privacy and /terms. The optional watchlist stores identifiers in a first-party
cookie; /privacy provides a same-origin control to clear it. Newsletter inputs
remain disabled and do not collect email addresses.
