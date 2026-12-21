# RepoPulso

**Find GitHub projects worth a closer look, not just the ones with the most stars.**

RepoPulso is a public discovery desk for GitHub repositories. It brings together fresh activity, under-the-radar tools, and older projects worth revisiting. Each listing shows why it surfaced, the evidence behind it, and what to check next.

**[Open the dashboard](https://alicelabs-llc.github.io/repopulso/)** · [Connect an agent](https://alicelabs-llc.github.io/repopulso/agents/) · [Subscribe via RSS](https://alicelabs-llc.github.io/repopulso/feed.xml) · [Read the beta release notes](https://github.com/alicelabs-llc/repopulso/releases/tag/v0.3.0-beta.1)

No GitHub account is needed to browse. The dashboard refreshes approximately hourly; scheduled builds can be delayed.

## Find your next repo

| Start here | What you get |
| --- | --- |
| [Pulse of the hour](https://alicelabs-llc.github.io/repopulso/pulse/) | Recent activity across the current sample. |
| [Rising Stars](https://alicelabs-llc.github.io/repopulso/rising/) | Recent repositories with traction, without mixing them with longtime favorites. |
| [Hidden Gems](https://alicelabs-llc.github.io/repopulso/gems/) | Smaller, active projects that can get buried in star-based rankings. |
| [Revival Candidates](https://alicelabs-llc.github.io/repopulso/revival/) | Older projects to revisit, with a suggested first check. |
| [Momentum](https://alicelabs-llc.github.io/repopulso/momentum/) | Observed changes in stars and the timestamps behind them. |
| [Community Feedback](https://alicelabs-llc.github.io/repopulso/community/) | Firsthand reports on what worked and what didn’t, alongside votes separate from GitHub stars. |

**Try it:** Search for a topic, narrow by signal and reported license, then open a repository’s evidence. Save it on your device or share a [comparison](https://alicelabs-llc.github.io/repopulso/compare/) with someone weighing the same options.

### How to read the signals

- **Stars are not momentum.** Lifetime totals and measured changes are separate. When there is no suitable baseline, the change is unknown, not zero.
- **A listing is not an audit.** RepoPulso samples public GitHub metadata; it does not install, run, or review listed code for security. Check the upstream license before reusing code.
- **Community and sponsorship are separate.** Written reviews are moderated, not verified purchases. [Editorial submissions](https://alicelabs-llc.github.io/repopulso/submit/) are free. Sponsored placements do not affect editorial rankings; the credits feature is a preview with no live checkout.

## Use RepoPulso with an agent

Add this **read-only Streamable HTTP** endpoint to an MCP-compatible client. No API key is needed.

```text
https://repopulso-mcp.eddyflores100.workers.dev/mcp
```

| MCP tool | Example arguments |
| --- | --- |
| `search_repositories` | `{"query":"rust","signal":"gems","limit":5}` |
| `repository_evidence` | Pass `repository` as an exact `owner/name`. |
| `compare_repositories` | Pass two different `owner/name` values as `a` and `b`. |

Tools read the current public snapshot. They cannot star repos, execute code, or determine license or integration compatibility.

[Official MCP Registry](https://registry.modelcontextprotocol.io/?q=io.github.alicelabs-llc%2Frepopulso) · [Discovery JSON](https://alicelabs-llc.github.io/repopulso/data/discovery.json) · [Observed history JSON](https://alicelabs-llc.github.io/repopulso/data/momentum.json)

## Run locally

From the repository root, with stable Rust and Cargo:

```sh
cargo test --locked
rustup target add wasm32-unknown-unknown
REPOPULSO_OFFLINE=1 cargo run --locked --bin pages -- pages-dist
rustc --edition 2024 --crate-type=cdylib --target wasm32-unknown-unknown \
  -C opt-level=s ui/search.rs -o pages-dist/search.wasm
```

This generates an offline fixture build in `pages-dist/`. The published site is built by [GitHub Actions](.github/workflows/pages.yml) and served by GitHub Pages. [Community service deployment](deploy/community/README.md) is separate.

To run the stdio MCP locally against that fixture:

```sh
cargo run --locked --bin repomcp -- pages-dist/data/discovery.json
```

## Help improve RepoPulso

- [Report a bug](https://github.com/alicelabs-llc/repopulso/issues) with the page, filters, and steps to reproduce it.
- [Suggest a repository](https://alicelabs-llc.github.io/repopulso/submit/) and tell us what makes it worth a look.
- If RepoPulso helped you find something useful, [star the project](https://github.com/alicelabs-llc/repopulso) to help others discover it.

The source repository is public; no open-source license is currently declared.

[Privacy](https://alicelabs-llc.github.io/repopulso/privacy/) · [Terms](https://alicelabs-llc.github.io/repopulso/terms/)

Created by AliceLabs LLC.
