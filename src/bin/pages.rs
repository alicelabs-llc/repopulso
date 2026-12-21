mod desk;
use chrono::{Days, NaiveDate, Utc};
use repopulso::{Edition, Repo, Source, clean, esc, feature_set, repo_ref, useful, total, initial, local_day, rank::{self, Ranked},view,compare,agents,legal};
use serde_json::{Value,json};
use std::{fs,path::Path,process::Command};
const PREFIX:&str="/repopulso";
const ORIGIN:&str="https://alicelabs-llc.github.io/repopulso";
const MCP:&str="https://repopulso-mcp.eddyflores100.workers.dev/mcp";
fn app_css()->String {
 format!("{}\n{}",include_str!("../style.css"),include_str!("../../ui/editorial.css"))
}

fn api(url:&str)->Option<Value>{
 let mut c=Command::new("curl");
 c.args(["-fsS","--connect-timeout","5","--max-time","9","-H","Accept: application/vnd.github+json","-H","User-Agent: RepoPulso-Pages"]);
 if let Ok(token)=std::env::var("GH_TOKEN"){if !token.is_empty(){c.arg("-H").arg(format!("Authorization: Bearer {token}"));}}
 let o=c.arg(url).output().ok()?;
 if !o.status.success(){return None}
 serde_json::from_slice(&o.stdout).ok()
}
fn extract(v:&Value, day:NaiveDate)->Option<Ranked>{
 let label=v["full_name"].as_str()?;let url=v["html_url"].as_str()?;
 let (host,id)=repo_ref(url)?;if host!="GitHub"||!label.eq_ignore_ascii_case(&id)||v["fork"]==true||v["archived"]==true||v["private"]==true{return None}
 let created=v["created_at"].as_str()?.get(..10)?.to_owned();let stars=v["stargazers_count"].as_u64()?;
 let description=clean(v["description"].as_str().unwrap_or(""),460);
 let text=format!("{label} {description} {} {}",v["topics"],v["language"]);
 let l=text.to_lowercase();
 if ["malware","phishing","jailbreak","exploit","offensive","weapon"].iter().any(|x|l.contains(x)){return None}
 let r=Repo{name:label.into(),host,url:url.into(),published:created.clone(),kind:"new".into(),description,license:v["license"]["spdx_id"].as_str().map(|s|clean(s,50)),stars,features:feature_set(&text),evidence:"Public GitHub metadata at build time. No security audit or code execution.".into(),practical:"Review the README and license, then test a small local example if appropriate.".into(),reviewed:false};
 if !useful(&r){return None}
 let last_push=v["pushed_at"].as_str().and_then(|s|s.get(..10)).map(str::to_owned);
 Some(Ranked{repo:r,created,last_push,observed:day.to_string(),change:None,span:None})
}
fn scan(days:u64,min:u64,day:NaiveDate)->(Vec<Ranked>,bool){
 let since=day.checked_sub_days(Days::new(days.saturating_sub(1))).unwrap_or(day);
 let q=format!("created:{since}..{day} stars:>={min} is:public archived:false fork:false");
 let q=url::form_urlencoded::byte_serialize(q.as_bytes()).collect::<String>();
 let v=api(&format!("https://api.github.com/search/repositories?q={q}&sort=stars&order=desc&per_page=50"));
 let items=v.as_ref().and_then(|v|v["items"].as_array());
 let out=items.into_iter().flatten().filter_map(|r|extract(r,day)).filter(|r|r.created.as_str()>=since.to_string().as_str()&&r.created.as_str()<=day.to_string().as_str()&&r.repo.stars>=min).take(20).collect();
 (out,items.is_some())
}
fn strip_forms(mut s:String)->String{
 while let Some(i)=s.find("<form"){let Some(n)=s[i..].find("</form>")else{break};s.replace_range(i..i+n+7,"");}s
}
fn rel(s:&str)->String{
 // Static project-site paths must retain the repository base prefix.
 s.replace("href=\"/#","href=\"/repopulso/#").replace("href=\"/\"","href=\"/repopulso/\"")
 .replace("href=\"/style.css","href=\"/repopulso/style.css")
 .replace("href=\"/feed.xml","href=\"/repopulso/feed.xml")
 .replace("href=\"/weekly\"","href=\"/repopulso/weekly/\"").replace("href=\"/hall-of-fame\"","href=\"/repopulso/hall-of-fame/\"")
 .replace("href=\"/compare\"","href=\"/repopulso/compare/\"").replace("href=\"/compare?","href=\"/repopulso/compare/#")
 .replace("href=\"/agents\"","href=\"/repopulso/agents/\"").replace("href=\"/projects\"","href=\"/repopulso/projects/\"")
 .replace("href=\"/privacy\"","href=\"/repopulso/privacy/\"").replace("href=\"/terms\"","href=\"/repopulso/terms/\"")
 .replace("href=\"/api/projects\"","href=\"/repopulso/data/projects.json\"")
 .replace("<a href=\"/?guardados=1\">Watchlist</a>","")
 .replace("See this week ↗","See this week ↗").replace(">Hall of Fame</a>",">Hall of Fame</a><a href=\"/repopulso/rising/\">Rising Stars</a>")
 .replace("Compare with another repository ↗","View example and comparison guide ↗")
}
fn save(root:&Path,p:&str,body:&str)->std::io::Result<()>{
 let f=root.join(p);if let Some(parent)=f.parent(){fs::create_dir_all(parent)?;}if p.ends_with("index.html") { fs::write(f,desk::workspace(p.trim_end_matches("index.html"),body)) } else { fs::write(f,body) }
}
fn static_shell(title:&str, intro:&str,body:&str)->String{
 rel(&format!("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{} · RepoPulso</title><link rel=\"stylesheet\" href=\"/style.css\"></head><body>{}<main id=\"content\"><section class=\"ranking-hero\"><p class=\"eyebrow\">REPOPULSO / GITHUB PAGES</p><h1>{}</h1><p>{}</p></section>{}</main>{}</body></html>",esc(title),view::nav(""),esc(title),esc(intro),body,view::footer()))
}
fn status(ok:bool)->&'static str{if ok{"GitHub sample checked at build time"}else{"Source unavailable at build time; no zero was inferred"}}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let out=std::env::args().nth(1).unwrap_or_else(||"pages-dist".into());let root=Path::new(&out);
 let now=chrono::DateTime::<Utc>::from(std::time::SystemTime::now());let day=local_day(now.timestamp_millis());let live=std::env::var("REPOPULSO_OFFLINE").is_err();
 let (daily,dok)=if live{scan(1,0,day)}else{(vec![],false)};
 let (mut week,wok)=if live{scan(7,1,day)}else{(vec![],false)};
 let (mut rising,rok)=if live{scan(30,100,day)}else{(vec![],false)};
 let seed=rank::seed();
 if !wok{week=seed.weekly.iter().filter(|r|r.created.as_str()>=rank::since_week(day).to_string().as_str()).cloned().collect();}
 if !rok{let lower=day.checked_sub_days(Days::new(29)).unwrap_or(day).to_string();rising=seed.weekly.iter().filter(|r|r.repo.stars>=100&&r.created>=lower&&r.created<=day.to_string()).cloned().collect();}
 rank::sorted(&mut rising,"stars");rank::sorted(&mut week,"stars");
 let mut e=Edition{date:day.to_string(),fetched_at:now.to_rfc3339(),repos:daily.into_iter().map(|r|r.repo).collect(),sources:vec![Source{host:"GitHub".into(),status:status(dok).into(),count:0}],initial:false};
 if !dok && e.date=="2026-12-21"{e.repos=initial().repos;e.sources[0].status="Using verified edition seed; live source unavailable".into();}
 e.repos.sort_by_key(|r|std::cmp::Reverse((total(r),r.stars)));
 e.sources[0].count=e.repos.iter().filter(|r|r.host=="GitHub").count();
 let home=desk::publish(root,now,live,&e.repos,&rising,&seed.hall)?;
 save(root,"index.html",&home)?;
 let h=view::page(&e,&[],Default::default(),None);
 let h=rel(&strip_forms(h)).replace("No account connection is required. We compare topics, not code or integration compatibility.","This static edition has a worked example in the <a href=\"/repopulso/compare/\">comparison guide</a>.");
 save(root,"daily/index.html",&h)?;
 let wh=rel(&strip_forms(rank::page("weekly",day,&week,"stars",status(wok))));
 save(root,"weekly/index.html",&wh)?;
 let mut preview=String::from("<section class=\"compare\"><p class=\"eyebrow\">NEW REPOSITORIES / 30 DAYS</p><h2>Rising Stars</h2><p>New projects with at least 100 lifetime stars, shown separately from the established Hall of Fame.</p><ol>");
 for r in rising.iter().take(5){preview.push_str(&format!("<li><a href=\"{}\">{}</a> · {} stars · created {}</li>",esc(&r.repo.url),esc(&r.repo.name),rank::stars(r.repo.stars),esc(&r.created)));}
 preview.push_str("</ol><p><a href=\"/repopulso/rising/\">See all Rising Stars ↗</a></p></section></main>");
 let hh=rel(&strip_forms(rank::page("hall",day,&seed.hall,"stars","Editorial snapshots; observed dates shown per repository"))).replace("</main>",&preview);
 save(root,"hall-of-fame/index.html",&hh)?;
 let rh=rel(&strip_forms(rank::page("weekly",day,&rising,"stars",status(rok)))).replace("Best of the Week","Rising Stars").replace("A rolling seven-day selection by creation date, with measured star changes only when a historical baseline exists.","Repositories created during the last 30 days with at least 100 lifetime stars. This is not a measure of stars gained this week.");
 save(root,"rising/index.html",&rh)?;
 let starts=initial().repos;
 let cmp=|r:&Repo|compare::Facts{repo:r.clone(),created:None,pushed:None,observed:Some("2026-12-21".into()),source:"Verified public edition snapshot".into()};
 save(root,"compare/index.html",&rel(&strip_forms(compare::page(&starts[0].url,&starts[1].url,Some(&cmp(&starts[0])),Some(&cmp(&starts[1]))))))?;
 let connector=serde_json::to_string_pretty(&json!({"mcpServers":{"repopulso":{"url":MCP}}}))?;
 let inner=format!(r#"<section class="rp-feature"><p class="eyebrow">READ-ONLY / STREAMABLE HTTP</p><h2>Connect without an API key</h2><p>Paste this URL into the remote MCP server field in a compatible client. In clients that accept URL-based configuration, use the example below.</p><pre><code>{MCP}</code></pre><details><summary>Example client configuration</summary><pre><code>{}</code></pre></details><div class="pair-links"><a href="{PREFIX}/data/mcp.json">MCP connection metadata ↗</a><a href="{PREFIX}/data/discovery.json">Raw JSON ↗</a><a href="{PREFIX}/llms.txt">Text guide ↗</a></div></section><ul class="rp-agent-tools"><li><h3>Search</h3><code>search_repositories</code><p>Find candidates by keyword and signal.</p></li><li><h3>Inspect</h3><code>repository_evidence</code><p>Read one repo’s sources, observed movement and reported license.</p></li><li><h3>Compare</h3><code>compare_repositories</code><p>Put two snapshot records side by side.</p></li></ul><p>Results are sampled public metadata, not a code audit. The service cannot install, buy, star or write to GitHub. Sponsorship data is separate and never changes search ordering.</p>"#,esc(&connector));
 save(root,"agents/index.html",&static_shell("Connect an Agent","Give MCP-compatible clients the same public repository evidence that powers the dashboard.",&inner))?;
 save(root,"sponsored/index.html",&static_shell("Sponsored Spotlight","A separate space for reviewed, booked repository placements.",&desk::sponsors::board(now)))?;
 let promotion=static_shell("Promote Your Repo","Use credits to plan a day, week or month of clearly labeled visibility. Reservations are reviewed first.",&desk::sponsors::promote()).replace("</body>",r#"<script type="module" src="/repopulso/credits-preview-v1.js"></script></body>"#);
 save(root,"promote/index.html",&promotion)?;
 save(root,"credits-preview-v1.js",include_str!("../../ui/credits.js"))?;
 save(root,"data/sponsored.json",&serde_json::to_string_pretty(&desk::sponsors::list(now))?)?;
 save(root,"data/mcp.json",&serde_json::to_string_pretty(&json!({"name":"RepoPulso","transport":{"type":"streamable-http","url":MCP},"auth":"none","read_only":true,"tools":["search_repositories","repository_evidence","compare_repositories"],"source":format!("{ORIGIN}/data/discovery.json")}))?)?;
 let submit=r#"<section class="rp-feature"><h2>Request a free editorial review</h2><p>Share a public repository and the concrete thing it helps someone do. Include a README, license and a demo or recent release if available. We review fit and evidence; submission does not guarantee inclusion, stars or a rating.</p><a class="cta" href="mailto:contacto@alicelabs.site?subject=RepoPulso%20editorial%20submission&amp;body=Public%20repository%20URL%3A%0AWhat%20it%20does%3A%0ARelease%20or%20demo%3A%0A">Submit by email</a><p><a href="/repopulso/sponsored/">Sponsored visibility is separate ↗</a></p></section>"#;
 save(root,"submit/index.html",&static_shell("Submit a Repository","Editorial submissions are free and independent of sponsored placements.",submit))?;
 save(root,"projects/index.html",&rel(&agents::portfolio()))?;
 let privacy=strip_forms(legal::privacy()).replace("The service processes your request, including search terms and public repository URLs you submit, to return results. Searches and comparisons submitted through web forms may appear in your address bar and browser history. Do not submit secrets or private repository links.","Search and filters on the discovery board are processed locally in your browser and are not sent to RepoPulso. Do not enter secrets or private repository links.").replace("Cloudflare-hosted infrastructure","GitHub Pages hosting").replace("GitHub, GitLab and Codeberg","GitHub at build time").replace("If you save a repository, RepoPulso sets a first-party cookie called <code>rp_watch</code>. It stores the identifiers of the repositories you saved in that browser, for up to one year from the last watchlist change. It is used to display your list, not for advertising. You can remove individual entries, clear the list below or clear site cookies in your browser.","This static GitHub Pages site does not set an application watchlist cookie. If you save a repository, its public URL stays in local storage on this browser and is not sent to RepoPulso. Clear site data in your browser or use the clear-saved control to remove it.");
 let privacy=privacy.replace("</main>",r#"<section class="compare"><h2>MCP and sponsorship</h2><p>Remote MCP sends the search and public repository identifiers you choose to a Cloudflare-hosted endpoint to answer the request. Do not enter secrets or private repository links. The endpoint does not require an account and does not write an application search history. If you request sponsorship, your email is sent through your own mail service to AliceLabs; this site does not collect payment details.</p></section></main>"#);
 let privacy=privacy.replace("</main>",r#"<section class="compare" id="community-privacy"><h2>Community votes and reviews</h2><p>When you vote or send feedback, RepoPulso stores your selected repository, verdict, optional text and review context, and timestamps using Cloudflare. A random browser key remains in local storage; the service stores a repository-specific derivative rather than the key. Cloudflare processes request metadata; a short-lived, keyed network counter helps limit abuse without recording raw addresses in the application database.</p><p>Approved reviews are public. Pending text is available to authorized moderators only. Do not include personal information or credentials. Use Withdraw on the same browser to remove your vote and review, or contact AliceLabs if you no longer have that browser. Clearing browser storage does not delete a submitted vote.</p></section></main>"#);
 save(root,"privacy/index.html",&rel(&privacy))?;
 save(root,"terms/index.html",&rel(&legal::terms().replace("Use the public API and MCP for read-only discovery.","Use public data files and MCP for read-only discovery.").replace("</main>",r#"<section class="compare"><h2>Sponsored placements</h2><p>Sponsored placements are labeled and appear separately from editorial recommendations. No placement buys stars, a score, inclusion in the organic feed, or guaranteed traffic. Booking details and price must be confirmed in writing before payment.</p></section><section class="compare"><h2>Community reviews</h2><p>Only submit firsthand feedback and distinguish your opinion from factual claims. Both praise and criticism are welcome. Do not submit personal data, harassment, ads, or manipulated votes. Moderation concerns content, not whether the opinion is positive. Votes are not a measure of verified purchases and do not affect editorial ranking.</p></section></main>"#)))?;
 save(root,"style.css",&app_css())?;
 save(root,"feed.xml",&view::rss(&e,ORIGIN))?;
 save(root,"data/edition.json",&serde_json::to_string_pretty(&e)?)?;
 save(root,"data/rising.json",&serde_json::to_string_pretty(&json!({"minimum_stars":100,"maximum_age_days":30,"rows":rising,"source_status":status(rok)}))?)?;
 save(root,"data/projects.json",&agents::projects().to_string())?;
 save(root,"llms.txt", &format!("# RepoPulso\n\n> Hourly open-source discovery desk by AliceLabs LLC. A sample of public repositories, not a security audit.\n\n## Read-only sources\n- [Observed star history]({ORIGIN}/data/momentum.json)\n- [MCP Streamable HTTP]({MCP}): read-only snapshot search, repository evidence and comparison.\n- [MCP connection guide]({ORIGIN}/agents/)\n- [Discovery data]({ORIGIN}/data/discovery.json): deduplicated repository records, public URLs and signals.\n- [Hourly activity]({ORIGIN}/data/pulse.json): recent pushes and observed star movement when comparable snapshots exist.\n- [Hidden gems]({ORIGIN}/data/gems.json): small, recently active repositories.\n- [Revival watch]({ORIGIN}/data/revival.json): older permissive-license candidates; inactivity does not establish abandonment.\n- [RSS]({ORIGIN}/feed.xml)\n- [Source code](https://github.com/alicelabs-llc/repopulso)\n\nUnknown measurements are null. Lifetime stars are distinct from movement. Verify repository license, source and timestamps before recommending reuse. No API key needed.\n"))?;
 let mut sitemap=String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?><urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">");
 for s in ["","pulse/","gems/","revival/","daily/","weekly/","rising/","hall-of-fame/","agents/","projects/","compare/","topics/","momentum/","community/","submit/","sponsored/","promote/","privacy/","terms/"]{sitemap.push_str(&format!("<url><loc>{ORIGIN}/{s}</loc></url>"));}
 sitemap.push_str("</urlset>");save(root,"sitemap.xml",&sitemap)?;
 save(root,"robots.txt",&format!("User-agent: *\nAllow: /\nSitemap: {ORIGIN}/sitemap.xml\n# For an origin-root deployment. On a GitHub Pages project path, the origin controls crawler policy.\n"))?;
 save(root,".nojekyll","")?;
 Ok(())
}
