# RepoPulso

An independent radar for public GitHub repositories. Find recent releases and activity, active small projects, and older tools worth a maintenance review. Use the evidence and reported license to decide what to try. No GitHub login is required.

**[Open RepoPulso](https://alicelabs-llc.github.io/repopulso/)** ·
[Connect an agent](https://alicelabs-llc.github.io/repopulso/agents/) ·
[RSS](https://alicelabs-llc.github.io/repopulso/feed.xml)

| Feature | Use it for |
| --- | --- |
| [Discovery dashboard](https://alicelabs-llc.github.io/repopulso/) | Search, filter by signal or license, save locally, or share a comparison. |
| [Momentum](https://alicelabs-llc.github.io/repopulso/momentum/) | Look at measured star changes and the underlying observation times. Missing baselines are not estimated. |
| [Topics](https://alicelabs-llc.github.io/repopulso/topics/) | Browse by what projects help you do. |
| [Community](https://alicelabs-llc.github.io/repopulso/community/) | Review firsthand feedback: what worked and what needs improvement. Written reviews are moderated; votes are not verified purchases. |
| [Submit a repository](https://alicelabs-llc.github.io/repopulso/submit/) | Request free editorial review. Sponsored placements are labeled and separate; the credits page is a preview, not a checkout. |

The site is in English and refreshes approximately hourly. GitHub can delay scheduled builds. Coverage is limited to a public sample; RepoPulso does not install or execute listed repositories. A listing is not a security review or permission to reuse code.

## Agents and data

- **MCP Streamable HTTP**: `https://repopulso-mcp.eddyflores100.workers.dev/mcp` (read-only, no key).
- **Local stdio**: `cargo run --locked --bin repomcp`. Pass `-- pages-dist/data/discovery.json` to use a fixture offline.
- **Data**: [Discovery JSON](https://alicelabs-llc.github.io/repopulso/data/discovery.json) · [Observed history JSON](https://alicelabs-llc.github.io/repopulso/data/momentum.json).

## Build and verify

```sh
cargo test --locked
REPOPULSO_OFFLINE=1 cargo run --locked --bin pages -- pages-dist
rustup target add wasm32-unknown-unknown
rustc --edition 2024 --crate-type=cdylib --target wasm32-unknown-unknown -C opt-level=s ui/search.rs -o pages-dist/search.wasm
```

GitHub Actions builds the static public site from Rust. Browser adapters handle interaction and send optional community feedback to a separate service; the website does not process payments. For the hosted MCP adapter, compile `repomcp` for Wasm and deploy it with `deploy/mcp/worker.mjs` and `fallback.txt`, a dated public data snapshot labeled as fallback. [Community deployment notes](deploy/community/README.md).

[Privacy](https://alicelabs-llc.github.io/repopulso/privacy/) · [Terms](https://alicelabs-llc.github.io/repopulso/terms/)

Created by AliceLabs LLC.
