use crate::{Edition,Repo,esc,match_score,license,score,total};
use std::fmt::Write;
#[derive(Default)]
pub struct Filters{pub query:String,pub host:String,pub kind:String,pub tag:String,pub saved:bool,pub watch:Vec<String>,pub min:u8}
pub struct Comparison{pub input:String,pub base:Option<Repo>,pub notice:String}
fn safe(r:&Repo)->&str{if crate::repo_ref(&r.url).is_some(){&r.url}else{"#"}}
pub fn key(r:&Repo)->String{format!("{}:{}",r.host,r.name)}
pub fn page(e:&Edition,history:&[String],f:Filters,c:Option<Comparison>)->String{
 let mut s=format!(r##"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta name="description" content="Open-source repository and release discovery, with licensing context."><title>RepoPulso · Open-source discovery</title><link rel="alternate" type="application/rss+xml" title="RepoPulso" href="/feed.xml"><link rel="stylesheet" href="/style.css"></head><body>{}<main id="content"><section class="hero"><div class="hero-copy"><p class="eyebrow"><b></b> THE OPEN-SOURCE FIELD GUIDE</p><h1>Find code<br><em>worth your time.</em></h1><p>New repositories, meaningful releases, and the evidence to decide what’s worth a closer look.</p><div class="hero-actions"><a class="cta" href="#edicion">Explore the edition ↓</a><a class="agent-link" href="/weekly">See this week ↗</a></div></div><div class="radar" aria-hidden="true"><div></div><i></i><b></b><small>DAILY SIGNAL</small></div></section><section class="strip" aria-label="Source coverage">"##,nav("/"));
 for src in &e.sources {let _=write!(s,"<div><span>{}</span><strong>{}</strong><small>{} from this source</small></div>",esc(&src.host),esc(&src.status),src.count);}
 s.push_str("</section><section id=\"edicion\" class=\"edition\"><div class=\"title\"><div><p class=\"eyebrow\">01 / EDITION</p><h2>Daily Pulse</h2>");
 let _=write!(s,"<p>{} · {} items in this edition</p></div><form class=\"history\" action=\"/#edicion\"><label for=\"dia\">Edition archive</label><select id=\"dia\" name=\"dia\"><option>{}</option>",esc(&e.date),e.repos.len(),esc(&e.date));
 for date in history.iter().filter(|d|*d!=&e.date){let _=write!(s,"<option>{}</option>",esc(date));}
 s.push_str("</select><button>View edition</button></form></div>");
 let _=write!(s,"<form class=\"filters\" action=\"/#edicion\"><input type=\"hidden\" name=\"dia\" value=\"{}\"><label>Search<input name=\"q\" placeholder=\"e.g. agents, Rust, OCR\" value=\"{}\" maxlength=\"80\"></label>",esc(&e.date),esc(&f.query));
 for (name,label,value,options) in [("host","Source",f.host.as_str(),vec![("","All sources"),("GitHub","GitHub"),("GitLab","GitLab"),("Codeberg","Codeberg")]),("tipo","Type",f.kind.as_str(),vec![("","All types"),("new","New repositories"),("release","New releases")])] {
   let _=write!(s,"<label>{label}<select name=\"{name}\">");for (k,v) in options {let _=write!(s,"<option value=\"{k}\" {}>{v}</option>",if k==value{"selected"}else{""});}s.push_str("</select></label>");
 }
 let _=write!(s,"<label>Topic<input name=\"tema\" placeholder=\"e.g. QA\" value=\"{}\" maxlength=\"35\"></label><label>Minimum score<input type=\"number\" name=\"min\" min=\"0\" max=\"10\" value=\"{}\"></label>",esc(&f.tag),f.min);
 if f.saved{s.push_str("<input type=\"hidden\" name=\"guardados\" value=\"1\">");}
 s.push_str("<button class=\"cta\">Apply filters</button></form>");
 s.push_str("<details class=\"method\"><summary>How the discovery score works</summary><p>Documentation and evidence: 3 points. Community signal: 2. Topic relevance: 3. License clarity: 2. Stars are not an audit; a new repo can be useful before it attracts attention. We do not copy or execute code from listings.</p><a href=\"https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository\">GitHub’s licensing guide ↗</a></details>");
 if f.saved{s.push_str("<p class=\"flag\">Showing repositories saved in this browser. Repositories outside this edition may appear in the archive.</p>");}
 s.push_str("<div class=\"cards\">");
 let query=f.query.to_lowercase();let tag=f.tag.to_lowercase();let mut shown=0;
 for r in &e.repos {
  if (!f.host.is_empty()&&r.host!=f.host)||(!f.kind.is_empty()&&r.kind!=f.kind)||(!tag.is_empty()&&!r.features.join(" ").to_lowercase().contains(&tag))|| total(r)<f.min|| (f.saved&&!f.watch.contains(&key(r))) ||(!query.is_empty()&&!format!("{} {} {}",r.name,r.description,r.features.join(" ")).to_lowercase().contains(&query)){continue}
  shown+=1; let (class,lab,risk)=license(r.license.as_deref()); let parts=score(r);
  let _=write!(s,r#"<article><div class="meta"><span>{}</span><span>{}</span><span>{}</span></div><div class="card-title"><h3><a href="{}">{}</a></h3><span class="score" title="Discovery score">{}/10</span></div><p>{}</p><div class="tags">{}</div><div class="use"><b>What to try</b><p>{}</p></div><div class="risk {}"><b>{}</b><small>{}</small><p>{}</p></div><details><summary>Evidence and score breakdown</summary><p>{}</p><p>Documentation {}/3 · community {}/2 · topics {}/3 · license {}/2</p></details><div class="actions"><a href="{}">Open repository ↗</a><a href="{}">Compare</a><form method="post" action="/seguimiento"><input type="hidden" name="id" value="{}"><input type="hidden" name="dia" value="{}"><button>{}</button></form></div></article>"#,
    esc(&r.host),if r.kind=="release"{"Release"}else{"New"},esc(&r.published),esc(safe(r)),esc(&r.name),total(r),esc(&r.description),r.features.iter().map(|x|format!("<span>{}</span>",esc(x))).collect::<Vec<_>>().join(""),esc(&r.practical),class,lab,esc(r.license.as_deref().unwrap_or("No verified identifier")),risk,esc(&r.evidence),parts[0],parts[1],parts[2],parts[3],esc(safe(r)),esc(&crate::compare::pair_href(&r.url,"")),esc(&key(r)),esc(&e.date),if f.watch.contains(&key(r)){"Remove from watchlist"}else{"Save"});
 }
 if shown==0{s.push_str("<p class=\"empty\">No results for these filters. An unavailable source does not mean nothing was published. <a href=\"/#edicion\">Clear filters</a></p>");} s.push_str("</div></section>");
 let _=write!(s,r##"<section id="comparar" class="compare"><p class="eyebrow">02 / COMPARISON</p><h2>How does it compare with your repo?</h2><p>Paste a public repository URL from GitHub, GitLab, or Codeberg. No account connection is required. We compare topics, not code or integration compatibility.</p><form action="/#comparar" method="get"><input type="hidden" name="dia" value="{}"><label>Your repository URL<input type="url" name="repo" required maxlength="270" value="{}" placeholder="https://github.com/organization/project"></label><button class="cta">Compare this edition</button></form>"##,esc(&e.date),esc(c.as_ref().map(|x|x.input.as_str()).unwrap_or("")));
 if let Some(c)=c {
  let _=write!(s,"<div role=\"status\" class=\"flag\">{}</div>",esc(&c.notice));
  if let Some(b)=c.base {let (_,lbl,_)=license(b.license.as_deref());let _=write!(s,"<p><b>{}</b> · {} · {}</p>",esc(&b.name),esc(b.license.as_deref().unwrap_or("License not verified")),lbl);
    let mut candidates=e.repos.iter().filter(|r| !crate::compare::same(r,&b)).collect::<Vec<_>>(); candidates.sort_by_key(|r|std::cmp::Reverse((match_score(r,&b).0.unwrap_or(0),total(r),r.stars))); for r in candidates.into_iter().take(12) { let (m,same,only)=match_score(r,&b); let _=write!(s,"<div class=\"result\"><b><a href=\"{}\">{}</a></b><p>Topic overlap: {}. Shared topics: {}. Topics found in this listing but not in your repository metadata: {}.</p><p><strong>Check compatibility:</strong> source code and dependencies were not compared. Check both licenses before copying or merging.</p><a href=\"{}\">Compare these two side by side ↗</a></div>",esc(safe(r)),esc(&r.name),m.map(|n|format!("{n}%")).unwrap_or("insufficient evidence".into()),esc(&if same.is_empty(){"no overlap found".into()}else{same.join(", ")}),esc(&if only.is_empty(){"none detected".into()}else{only.join(", ")}),esc(&crate::compare::pair_href(&b.url,&r.url))); }
  }
 }
 s.push_str(r#"</section><section class="subscribe" id="boletin"><p class="eyebrow">03 / NEWSLETTER</p><h2>Get the daily newsletter</h2><p>A daily selection of new repositories, releases, and practical ideas to try. Gmail, Outlook, and work addresses will all be supported.</p><form class="newsletter" aria-describedby="estado-boletin"><label for="correo-boletin">Your email address</label><div><input type="email" id="correo-boletin" autocomplete="email" placeholder="you@example.com" disabled><button type="button" disabled>Subscribe</button></div><p id="estado-boletin">Coming soon. We are not collecting addresses yet. When subscriptions open, you will confirm your address and can unsubscribe at any time.</p></form><a class="cta" href="/feed.xml">Follow via RSS ↗</a></section></main>"#);s.push_str(footer());s.push_str("</body></html>");
 s
}
pub fn rss(e:&Edition,origin:&str)->String{
 let mut s=format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><rss version=\"2.0\"><channel><title>RepoPulso</title><link>{}</link><description>Daily open-source repository discovery</description><language>en</language>",esc(origin));
 for r in &e.repos { let _=write!(s,"<item><title>{} · {}/10</title><link>{}</link><guid isPermaLink=\"false\">{}</guid><description>{} {} {}</description></item>",esc(&r.name),total(r),esc(safe(r)),esc(&format!("{}:{}:{}:{}",r.host,r.name,r.kind,r.published)),esc(&r.description),esc(&r.practical),esc(license(r.license.as_deref()).1));}
 s.push_str("</channel></rss>");s
}

pub fn nav(current:&str)->String {
 let mut s=String::from(r##"<a class="skip" href="#content">Skip to content</a><header><nav aria-label="Main navigation"><a href="/" class="brand" aria-label="RepoPulso home"><i aria-hidden="true">◉</i> repo<span>pulso</span></a><div class="nav-links">"##);
 for (href,path,label) in [("/","/","Daily"),("/weekly","/weekly","Weekly"),("/hall-of-fame","/hall-of-fame","Hall of Fame"),("/compare","/compare","Compare"),("/agents","/agents","Agents"),("/projects","/projects","Projects"),("/?guardados=1","/watchlist","Watchlist")] {
  let _=write!(s,"<a href=\"{href}\"{}>{label}</a>",if current==path{" aria-current=\"page\""}else{""});
 }
 s.push_str("</div></nav></header>");s
}
pub fn footer()->&'static str{
 r#"<footer class="site-footer"><div class="footer-company"><strong>RepoPulso</strong><span>A product of <a href="https://www.alicelabs.site/">AliceLabs LLC</a> · © 2026 AliceLabs LLC</span></div><div class="footer-links" aria-label="Policy and contact links"><a href="/privacy">Privacy policy</a><a href="/terms">Terms of use</a><a href="mailto:contacto@alicelabs.site">Contact</a><a href="/feed.xml">RSS feed ↗</a></div></footer>"#
}
