# RepoPulso community feedback

Pages holds the public interface. The Worker exposes `GET/POST /v1/community`
for the Pages origin. The SQLite-backed Durable Object class is
`CommunityLedger`, binding `COMMUNITY`, object name `public-catalog-v1`.
Create the namespace once with a SQLite migration. Preserve the namespace and
bindings on updates. Configure `ABUSE_KEY` as a generated Worker secret; never
commit it. The Worker needs three modules: `worker.mjs`, `communitywire.wasm`,
and `catalog.txt` (a JSON array of current, verified public repository keys,
e.g. `github/owner/name`). Build the Wasm with
`cargo build --locked --release --bin communitywire --target wasm32-unknown-unknown`.
It validates incoming submissions; the HTTP adapter enforces the Pages origin,
uses scoped browser keys, and applies a short-lived network rate limit. The
Worker resolves the regular catalog from the public discovery snapshot and
uses the packaged catalog on fetch failures.

## Moderating reviews (private)

Use the account's authenticated Cloudflare Durable Object SQL query endpoint for
this namespace, object `public-catalog-v1`. Do not expose an admin route. Read
only pending text needed for moderation. Approve or reject regardless of
sentiment: reasons for rejection include no firsthand observations, personal
data, harassment, spam, or promotional text posing as an independent review.
Use the exact reviewed content timestamp as a concurrency guard.

```sql
SELECT id, repo, verdict, usage, works, fails, updated
FROM reviews WHERE moderation='pending' ORDER BY updated LIMIT 25;
UPDATE reviews SET moderation='approved'
WHERE id=? AND updated=? AND moderation='pending';
```

Use `'rejected'` for rejected text. Either way the vote remains independent.
Only approved text is returned by the public API. Republishing edited text
requires a new moderation decision. Use the public Withdraw button to erase
the browser's own vote and written review. The public API accepts no names,
email, or payment credentials. Do not copy private review text out of the
review queue or include it in ordinary logs. Counts are per browser, not
verified customers and not part of the editorial or sponsorship scoring.
