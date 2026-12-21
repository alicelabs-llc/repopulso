use crate::view::{footer, nav};

pub const COMPANY: &str = "AliceLabs LLC";
pub const COMPANY_URL: &str = "https://www.alicelabs.site/";
pub const CONTACT: &str = "contacto@alicelabs.site";

fn page(path: &str, title: &str, intro: &str, body: &str) -> String {
 format!(r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>{title} · RepoPulso</title><link rel="stylesheet" href="/style.css"></head><body>{}<main id="content"><section class="ranking-hero"><p class="eyebrow">REPOPULSO / ALICE LABS</p><h1>{title}</h1><p>{intro}</p></section><div class="legal-copy">{body}</div></main>{}</body></html>"#, nav(path), footer())
}
pub fn privacy() -> String {
 page("/privacy","Privacy policy","How RepoPulso handles information. Updated December 21, 2026.",&format!(r#"
 <section><h2>Who runs RepoPulso</h2><p>RepoPulso is operated by {COMPANY}. Questions, requests to access or correct information you sent us, and deletion requests can be sent to <a href="mailto:{CONTACT}">{CONTACT}</a>.</p></section>
 <section><h2>Browsing and searches</h2><p>No account is required. The service processes your request, including search terms and public repository URLs you submit, to return results. Searches and comparisons submitted through web forms may appear in your address bar and browser history. Do not submit secrets or private repository links.</p><p>RepoPulso caches public repository metadata, edition data and repository star snapshots. These caches are not personal watchlists.</p></section>
 <section><h2>Watchlist cookie</h2><p>If you save a repository, RepoPulso sets a first-party cookie called <code>rp_watch</code>. It stores the identifiers of the repositories you saved in that browser, for up to one year from the last watchlist change. It is used to display your list, not for advertising. You can remove individual entries, clear the list below or clear site cookies in your browser.</p><form method="post" action="/watchlist/clear"><button type="submit">Clear my watchlist cookie</button></form></section>
 <section><h2>Hosting and other sites</h2><p>Cloudflare-hosted infrastructure delivers the service. Infrastructure providers may process standard request data, such as IP addresses and browser information, for delivery and security. To retrieve public repository information, RepoPulso uses APIs from GitHub, GitLab and Codeberg. Opening a link to another site is subject to that site's own policies.</p></section>
 <section><h2>Newsletter and contact</h2><p>The newsletter form is disabled and does not collect email addresses. If you email us, we receive your email address, message and any attachments you send, and use them to respond and handle your request. Please do not send passwords, access tokens or unrelated sensitive information.</p></section>
 "#))
}
pub fn terms() -> String {
 page("/terms","Terms of use","What RepoPulso offers and how to use its listings. Updated December 21, 2026.",&format!(r#"
 <section><h2>Public discovery service</h2><p>{COMPANY} provides RepoPulso to help you discover public repositories and releases. Coverage varies by source and date. Availability, scores, links and metadata may change or contain errors. A missing result is not proof that no repository exists.</p></section>
 <section><h2>Licenses and third-party content</h2><p>Repositories and their content belong to their respective rights holders. Listing a repository does not grant permission to reuse its code, models, assets or data. Verify the license and notices for the exact version you intend to use. If no applicable license is clear, get permission before copying or distributing.</p></section>
 <section><h2>Verify before you build</h2><p>Scores, stars and topic overlap help you prioritize research. They do not establish safety, compatibility or legal permission. RepoPulso does not install or execute listed projects. Review the original source before using it.</p></section>
 <section><h2>Responsible access</h2><p>Use the public API and MCP for read-only discovery. Do not submit credentials, probe private repositories, overwhelm the service or interfere with other users.</p><p>If you notice an inaccurate attribution, a broken link or material that should be reviewed, email <a href="mailto:{CONTACT}">{CONTACT}</a> with the affected URL.</p></section>
 "#))
}
#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn legal_pages_use_shared_footer_and_explain_watchlist() {
  let s=privacy();
  assert!(s.contains(COMPANY)&&s.contains(CONTACT)&&s.contains("rp_watch")&&s.contains("/watchlist/clear"));
  assert!(s.contains("does not collect email addresses"));
  assert!(terms().contains("does not grant permission"));
  assert!(footer().contains("/privacy")&&footer().contains("/terms"));
 }
}
