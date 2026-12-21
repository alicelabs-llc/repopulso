mod community;
mod intel;
pub(super) mod sponsors;
mod shell;
pub(super) use shell::workspace;
use super::{api,extract,save,static_shell,Ranked};
use chrono::{DateTime,Days,NaiveDate,Utc};
use repopulso::{esc,license,local_day,rank};
use serde::{Deserialize,Serialize};
use serde_json::json;
use std::collections::{BTreeMap,BTreeSet};
use std::{fmt::Write,fs,path::Path};
const BASE:&str="/repopulso";
const CACHE:&str=".repopulso-state/snapshot.json";
const MAX_ROWS:usize=12;

#[derive(Clone,Serialize,Deserialize)]
struct Sample { at: DateTime<Utc>, stars:u64, pushed:Option<DateTime<Utc>>, #[serde(default)] history:Vec<intel::Point> }
#[derive(Clone,Serialize)]
struct Card { repo:Ranked, observed_at:DateTime<Utc>, last_push:Option<DateTime<Utc>>,
    forks:Option<u64>, open_issues_and_prs:Option<u64>, delta_stars:Option<i64>, elapsed_minutes:Option<i64>, push_changed:bool, evidence:&'static str, reason:String }
#[derive(Serialize)]
struct Shelf { title:&'static str, slug:&'static str, criteria:&'static str, queries:usize, succeeded:usize,
    sample_size:usize, individually_verified:usize, rows:Vec<Card> }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Lane { News, Gems, Revival }
impl Lane {
    fn spec(self)->(&'static str,&'static str,&'static str) { match self {
        Self::News=>("Market Pulse","pulse","Recent public code activity from a sample of GitHub development repositories. A push is not necessarily a release. Star movement is shown only when two observations exist."),
        Self::Gems=>("Hidden Gems","gems","Development repositories with fewer than 100 lifetime stars, created within the last 180 days and pushed within the last 30. A useful description, a topic match, and a reported permissive license are needed for this shortlist."),
        Self::Revival=>("Revival Watch","revival","Repositories at least two years old with no recorded code push for at least a year, a reported permissive license and some prior adoption. Candidates to evaluate, not projects we certify as abandoned or ready to adopt.")
    }}
    fn intents(self,d:NaiveDate)->Vec<(String,&'static str)> {
        let back=|n|d.checked_sub_days(Days::new(n)).unwrap_or(d);
        let dates=match self{
            Self::News=>format!("pushed:>={} stars:>=1",back(2)),
            Self::Gems=>format!("created:>={} pushed:>={} stars:2..99",back(180),back(30)),
            Self::Revival=>format!("created:<={} pushed:<={} stars:10..5000",back(730),back(365)),
        };
        let sort=match self{Self::Revival=>"stars",_=>"updated"};
        ["topic:developer-tools","topic:automation","language:Rust","topic:accessibility"].into_iter()
            .map(|topic|(format!("{dates} {topic} is:public archived:false fork:false mirror:false"),sort)).collect()
    }
}
fn within(lane:Lane,r:&Ranked,pushed:Option<DateTime<Utc>>,now:DateTime<Utc>)->bool {
    let d=local_day(now.timestamp_millis());
    let Ok(created)=NaiveDate::parse_from_str(&r.created,"%Y-%m-%d") else{return false};
    let age=(d-created).num_days();
    let Some(p)=pushed else{return false};
    if p>now||age<0{return false}
    let push_age=now.signed_duration_since(p).num_hours();
    let permitted=license(r.repo.license.as_deref()).0=="permissive";
    match lane {
        Lane::News=>push_age<=48,
        Lane::Gems=>age<=180 && push_age<=30*24 && (2..100).contains(&r.repo.stars) && permitted,
        Lane::Revival=>age>=730 && push_age>=365*24 && (10..=5000).contains(&r.repo.stars) && permitted,
    }
}
fn improve_hint(features:&[String])->&'static str{
 for name in ["Accessibility","MCP","Automation","QA","Development"] {
    if features.iter().any(|s|s==name){return match name{
        "Accessibility"=>"Run a keyboard-only smoke test and review the current accessibility gaps.",
        "MCP"=>"Check the protocol version and replay one read-only request with sample data.",
        "Automation"=>"Run one workflow with synthetic inputs and check dependency health.",
        "QA"=>"Run one representative test and check current runtime support.",
        _=>"Try a reproducible build on a supported toolchain and check the examples.",
    }}
 } "Start with a clean build and a small documentation or test update."
}
fn explain(lane:Lane,r:&Ranked)->String {
 let first=r.repo.features.first().map(String::as_str).unwrap_or("Development");
 match lane {
    Lane::News=>format!("Recent code push in {first}. Check the commit history for the actual change before drawing conclusions."),
    Lane::Gems=>format!("An active {first} project still under 100 stars. {}",improve_hint(&r.repo.features)),
    Lane::Revival=>format!("Older {first} project with a permissive license and no recorded push in at least a year. {}",improve_hint(&r.repo.features)),
 }
}
fn parse_time(v:&serde_json::Value)->Option<DateTime<Utc>>{
 DateTime::parse_from_rfc3339(v["pushed_at"].as_str()?).ok().map(|x|x.with_timezone(&Utc))
}
fn compare(s:Option<&Sample>, now:DateTime<Utc>, n:u64, pushed:Option<DateTime<Utc>>)->(Option<i64>,Option<i64>,bool){
 let Some(s)=s else{return(None,None,false)};
 let t=now.signed_duration_since(s.at).num_minutes();
 if !(20..=180).contains(&t){return(None,None,false)}
 let d=i64::try_from(n).ok().zip(i64::try_from(s.stars).ok()).map(|(a,b)|a-b);
 (d,Some(t),pushed.zip(s.pushed).is_some_and(|(new,old)|new>old))
}
fn scan(lane:Lane,now:DateTime<Utc>,live:bool,old:&BTreeMap<String,Sample>,next:&mut BTreeMap<String,Sample>)->Shelf{
 let d=local_day(now.timestamp_millis());let intents=lane.intents(d);
 let mut succeeded=0;let mut seen=BTreeSet::new();let mut found=Vec::new();
 // Four bounded search lanes, followed by direct checks for shortlisted repositories.
 if live { for (q,sort) in &intents {
    let query=url::form_urlencoded::byte_serialize(q.as_bytes()).collect::<String>();
    let Some(v)=api(&format!("https://api.github.com/search/repositories?q={query}&sort={sort}&order=desc&per_page=12"))else{continue};
    let Some(items)=v["items"].as_array()else{continue};succeeded+=1;
    for item in items {
       if let Some(r)=extract(item,d){if within(lane,&r,parse_time(item),now)&&seen.insert(r.repo.name.to_ascii_lowercase()){found.push(r);}}
    }
 }}
 let n=found.len();let mut cards=Vec::new();
 // A failed primary lookup is not promoted into the verified shortlist.
 for hint in found.into_iter().take(MAX_ROWS+4) {
    if cards.len()>=MAX_ROWS{break}
    let key=hint.repo.name.to_ascii_lowercase();
    let Some(v)=api(&format!("https://api.github.com/repos/{}",hint.repo.name))else{continue};
    let Some(r)=extract(&v,d)else{continue};let push=parse_time(&v);
    if !r.repo.name.eq_ignore_ascii_case(&hint.repo.name)||!within(lane,&r,push,now){continue}
    let (delta,minutes,changed)=compare(old.get(&key),now,r.repo.stars,push);
    next.insert(key.clone(),intel::merge(old.get(&key),now,r.repo.stars,push));
    cards.push(Card{reason:explain(lane,&r),repo:r,observed_at:now,last_push:push,forks:v["forks_count"].as_u64(),open_issues_and_prs:v["open_issues_count"].as_u64(),delta_stars:delta,elapsed_minutes:minutes,push_changed:changed,evidence:"Verified against the GitHub repository API; README, dependencies and runtime not audited."});
 }
 match lane {
  Lane::News=>cards.sort_by_key(|x|std::cmp::Reverse((x.push_changed,x.delta_stars,x.last_push))),
  Lane::Gems=>cards.sort_by_key(|x|std::cmp::Reverse((repopulso::total(&x.repo.repo), x.last_push))),
  Lane::Revival=>cards.sort_by_key(|x|std::cmp::Reverse((x.forks.unwrap_or(0), x.repo.repo.features.len(), x.repo.repo.stars))),
 }
 let(title,slug,criteria)=lane.spec();
 Shelf{title,slug,criteria,queries:intents.len(),succeeded,sample_size:n,individually_verified:cards.len(),rows:cards}
}
fn block(s:&Shelf,now:DateTime<Utc>)->String{
 let mut h=String::new();
 let evidence=if s.succeeded==0{"Source unavailable for this refresh. No zero-result claim is made."}else if s.rows.is_empty(){"No candidates passed direct verification in this limited sample."}else{"This is a shortlist, not all of GitHub."};
 let _=write!(h,"<section class=\"compare\"><p class=\"eyebrow\">GITHUB / HOURLY SAMPLE</p><h2>Coverage and timing</h2><p>Snapshot: <time datetime=\"{}\">{} UTC</time>. {} of {} search queries succeeded; {} matching candidates, {} individually verified. {}</p><p>GitHub Actions runs approximately hourly. A missing baseline is shown as a dash, not zero. This feed is not real-time streaming.</p><a href=\"{BASE}/data/{}.json\">Download {} JSON ↗</a></section><div class=\"cards\">",now.to_rfc3339(),now.format("%Y-%m-%d %H:%M"),s.succeeded,s.queries,s.sample_size,s.individually_verified,evidence,s.slug,s.title);
 for x in &s.rows {
  let r=&x.repo.repo;
  let push=x.last_push.map(|p|p.format("%Y-%m-%d %H:%M UTC").to_string()).unwrap_or_else(||"Not confirmed".into());
  let delta=x.delta_stars.zip(x.elapsed_minutes).map(|(d,m)|format!("{d:+} in {m} min")).unwrap_or_else(||"—".into());
  let (_,_,caution)=license(r.license.as_deref());
  let fork_count=x.forks.map(rank::stars).unwrap_or_else(||"—".into());
  let open_count=x.open_issues_and_prs.map(rank::stars).unwrap_or_else(||"—".into());
  let community=format!("<p class=\"evidence\">{fork_count} forks · {open_count} open issues and PRs reported. These counts are not proof of active users or maintainer intent.</p>");
  let _=write!(h,"<article><div class=\"meta\"><span>GitHub</span><span>Created {}</span></div><h3><a href=\"{}\">{}</a></h3><p>{}</p><dl class=\"desk-stats\"><div><dt>Lifetime stars</dt><dd>{}</dd></div><div><dt>Observed movement</dt><dd>{}</dd></div><div><dt>Last push</dt><dd>{}</dd></div></dl>{community}<div class=\"use\"><b>Why it’s here</b><p>{}</p></div><p><b>License:</b> {}. {}</p><details><summary>Evidence</summary><p>{}</p></details></article>",esc(&x.repo.created),esc(&r.url),esc(&r.name),esc(&r.description),rank::stars(r.stars),esc(&delta),esc(&push),esc(&x.reason),esc(r.license.as_deref().unwrap_or("Not verified")),esc(caution),x.evidence);
 }
 h.push_str("</div>");h
}
pub fn publish(root:&Path,now:DateTime<Utc>,live:bool,daily:&[repopulso::Repo],rising:&[Ranked],hall:&[Ranked])->Result<String,Box<dyn std::error::Error>>{
 let old:BTreeMap<String,Sample>=fs::read(CACHE).ok().and_then(|x|serde_json::from_slice(&x).ok()).unwrap_or_default();
 let mut next=old.clone();next.retain(|_,x|now.signed_duration_since(x.at).num_hours()<=intel::RETAIN_HOURS&&x.at<=now);
 let mut ticker=String::from("<section class=\"desk-tape\" aria-label=\"Hourly discovery feeds\">");
 let mut shelves=Vec::new();
 for lane in [Lane::News,Lane::Gems,Lane::Revival] {
  let s=scan(lane,now,live,&old,&mut next);
  let html=static_shell(s.title,s.criteria,&block(&s,now));
  save(root,&format!("{}/index.html",s.slug),&html)?;
  save(root,&format!("data/{}.json",s.slug),&serde_json::to_string_pretty(&json!({"refreshed_at":now,"cadence":"hourly scheduled, not streaming","source":"GitHub public metadata","shelf":s}))?)?;
  let label=if s.succeeded==0{"Source unavailable".into()}else{format!("{} verified",s.rows.len())};
  let _=write!(ticker,"<a href=\"{BASE}/{}/\"><span>{}</span><strong>{}</strong></a>",s.slug,s.title,label);
  shelves.push(s);
 }
 ticker.push_str("</section>");
 if next.len()>420{
  let mut keys=next.iter().map(|(k,p)|(p.at,k.clone())).collect::<Vec<_>>();
  keys.sort();for (_,key) in keys.into_iter().take(next.len()-420){next.remove(&key);}
 }
 if live&&!next.is_empty(){fs::create_dir_all(".repopulso-state")?;fs::write(CACHE,serde_json::to_string(&next)?)?;}
 unified(root,now,&ticker,&shelves,daily,rising,hall,&next)
}
#[cfg(test)]mod tests{
 use super::*;
 fn date(t:&str)->DateTime<Utc>{DateTime::parse_from_rfc3339(t).unwrap().with_timezone(&Utc)}
 #[test]fn no_synthetic_momentum(){
  let now=date("2026-12-21T19:10:00Z");assert_eq!(compare(None,now,123,None),(None,None,false));
  let old=Sample{at:date("2026-12-21T18:10:00Z"),stars:125,pushed:Some(date("2026-12-21T18:00:00Z")),history:vec![]};
  assert_eq!(compare(Some(&old),now,123,Some(date("2026-12-21T19:00:00Z"))),(Some(-2),Some(60),true));
  assert_eq!(compare(Some(&old),date("2026-12-22T19:10:00Z"),170,None),(None,None,false));
 }
 #[test]fn revival_requires_positive_license_and_real_date(){
  let now=date("2026-12-21T19:10:00Z");let mut r=rank::seed().hall.remove(0);r.created="2020-03-01".into();r.repo.stars=200;
  r.repo.license=None;let push=Some(date("2024-09-10T12:00:00Z"));
  assert!(!within(Lane::Revival,&r,push,now));
  r.repo.license=Some("MIT".into());assert!(within(Lane::Revival,&r,push,now));assert!(!within(Lane::Revival,&r,None,now));
 }
 #[test]fn fresh_gems_exclude_big_repos(){
  let now=date("2026-12-21T19:10:00Z");let mut r=rank::seed().weekly.remove(0);r.created="2026-12-20".into();
  r.repo.license=Some("MIT".into());r.repo.stars=99;let push=Some(date("2026-12-21T17:00:00Z"));
  assert!(within(Lane::Gems,&r,push,now));r.repo.stars=100;assert!(!within(Lane::Gems,&r,push,now));
 }
}

const LABELS:[(u32,&str);6]=[(1,"Recent activity"),(2,"Hidden gem"),(4,"Revival candidate"),(8,"New today"),(16,"Rising star"),(32,"Hall of Fame")];

#[derive(Clone,Serialize)]
struct Unified<'a> {
    repo: &'a repopulso::Repo,
    marks:u32,
    checked:Option<&'a Card>,
    pushed:Option<&'a str>,
    trend:intel::Trend,
    profile:Option<String>,
}
fn put<'a>(rows:&mut BTreeMap<String,Unified<'a>>,r:&'a repopulso::Repo,flag:u32,x:Option<&'a Card>,pushed:Option<&'a str>) {
 let key=format!("{}:{}",r.host,r.name).to_ascii_lowercase();
 let row=rows.entry(key).or_insert(Unified{repo:r,marks:0,checked:None,pushed,trend:Default::default(),profile:intel::url(r)});
 row.marks|=flag;
 if let Some(c)=x {row.repo=r;row.checked=Some(c);row.pushed=pushed;}
}
fn own_caution(m:&Unified)->String{
 if let Some(c)=m.checked{return c.reason.clone()}
 if m.marks&8!=0{"Found in the daily sample. Start by reviewing the README and confirming what is usable today.".into()}
 else if m.marks&16!=0{"A young repository with substantial lifetime stars. Review recent changes rather than assuming continued growth.".into()}
 else{"An established project in the editorial shortlist. Compare current documentation with your requirements.".into()}
}
fn unified(root:&Path,now:DateTime<Utc>,_ticker:&str,shelves:&[Shelf],daily:&[repopulso::Repo],rising:&[Ranked],hall:&[Ranked],samples:&BTreeMap<String,Sample>)->Result<String,Box<dyn std::error::Error>> {
 let mut map=BTreeMap::new();
 for t in daily{put(&mut map,t,8,None,None);}
 for r in rising{put(&mut map,&r.repo,16,None,r.last_push.as_deref())}
 for r in hall{put(&mut map,&r.repo,32,None,r.last_push.as_deref())}
 for (s,flag) in shelves.iter().zip([1,2,4]){
   for c in &s.rows{put(&mut map,&c.repo.repo,flag,Some(c),c.repo.last_push.as_deref())}
 }
 let mut rows=map.into_values().collect::<Vec<_>>();
 for row in &mut rows {
   row.trend=intel::trend(samples.get(&row.repo.name.to_ascii_lowercase()),row.checked);
 }
 intel::publish(root,now,&rows,samples)?;
 community::board(root,&rows)?;
 rows.sort_by(|a,b|b.marks.count_ones().cmp(&a.marks.count_ones()).then_with(||b.checked.is_some().cmp(&a.checked.is_some())).then_with(||b.checked.and_then(|c|c.delta_stars).cmp(&a.checked.and_then(|c|c.delta_stars))).then_with(||repopulso::total(b.repo).cmp(&repopulso::total(a.repo))).then_with(||a.repo.name.cmp(&b.repo.name)));
 let mut h=String::new();
 let _=write!(h,r#"<section class="rp-title"><div><p class="eyebrow">THE OPEN-SOURCE WIRE</p><h1 id="workspace-title">Discovery overview</h1><p id="workspace-intro">Hourly GitHub signals. Find what moved, what just arrived, and what deserves a second look.</p></div><div class="rp-fresh"><span>HOURLY SNAPSHOT</span><time datetime="{}">{} UTC</time></div></section><div id="workspace-metrics" class="rp-metrics">"#,now.to_rfc3339(),now.format("%d %b · %H:%M"));
 for (label,route,mask) in [("Hourly pulse","pulse/",1),("New today","daily/",8),("Hidden gems","gems/",2),("Revival watch","revival/",4)] {
   let count=rows.iter().filter(|r|r.marks & mask != 0).count();
   let amount=if count==0 {"—".to_owned()}else{count.to_string()};
   let _=write!(h,r#"<a href="{BASE}/{route}"><span>{label}</span><strong>{amount}</strong><small>Open view ↗</small></a>"#);
 }
 h.push_str("</div>");
 if let Some(m)=rows.iter().find(|r|r.marks&2!=0).or_else(||rows.iter().find(|r|r.marks&1!=0)){
   let r=m.repo;
   let spotlight=if m.marks&2!=0 {"Hidden gem"}else{"Recent activity"};
   let href=m.profile.clone().unwrap_or_else(||r.url.clone());
   let _=write!(h,r#"<section class="rp-feature rp-lead" id="workspace-feature"><div><p class="eyebrow">EDITORIAL SPOTLIGHT · {spotlight}</p><h2><a href="{}">{}</a></h2><p>{}</p></div><a class="cta" href="{}">Read the signal</a></section>"#,esc(&href),esc(&r.name),esc(&r.description),esc(&href));
 }
 h.push_str(r#"<section class="rp-results-head" id="discover"><h2 id="workspace-results">Repository explorer</h2><div class="pair-links"><a href="/repopulso/community/">Votes &amp; reviews</a><a href="/repopulso/data/discovery.json">JSON snapshot ↗</a></div></section>"#);
 h.push_str(r#"<form id="desk-filters"><fieldset class="unified-filters" disabled><legend>Filter this snapshot</legend><label>Search repositories<input type="search" id="desk-query" placeholder="e.g. Rust, automation, MIT" maxlength="120" autocomplete="off"></label><label>Signal<select id="desk-signal"><option value="0">All signals</option>"#);
 for (k,title) in LABELS{let _=write!(h,"<option value=\"{k}\">{title}</option>");}
 h.push_str(r#"</select></label><label>License<select id="desk-license"><option value="0">All licenses</option><option value="1">Permissive</option><option value="2">Not verified</option><option value="3">Needs review</option></select></label><label>Sort by<select id="desk-order"><option value="editorial">Discovery order</option><option value="star">Lifetime stars</option><option value="movement">Recent observed gain</option><option value="day">Measured ~24h gain</option><option value="week">Measured ~7d gain</option><option value="latest">Last push</option></select></label><button type="reset">Reset</button></fieldset><p id="desk-hint">Loading browser search. The full snapshot is readable below.</p><noscript><p>Search requires WebAssembly. All snapshot cards are available below.</p></noscript></form><p id="desk-count" role="status">"#);
 let _=write!(h,"{} repositories</p><p class=\"empty\" id=\"desk-empty\" hidden>No repositories match these filters.</p><div class=\"view-tools\" id=\"desk-tools\" hidden><label><input type=\"checkbox\" id=\"desk-saved\"> Saved only</label><button type=\"button\" id=\"desk-density\" aria-pressed=\"false\">Cards view</button><button type=\"button\" id=\"desk-copy-view\">Copy current view</button></div><p id=\"desk-feedback\" role=\"status\"></p><section id=\"desk-shared\"></section><section id=\"desk-compare\" class=\"compare-panel\" hidden aria-label=\"Selected repository comparison\"></section><section class=\"cards unified-results compact-results\" aria-label=\"Repository results\">",rows.len());
 for m in &rows{
   let r=m.repo;
   let (state,label,caution)=license(r.license.as_deref());
   let cls=match state{"permissive"=>1,"unknown"=>2,_=>3};
   let index=format!("{} {} {} {} {}",r.name,r.description,r.features.join(" "),r.license.as_deref().unwrap_or("unverified license"),r.host);
   let movement=m.checked.and_then(|c|c.delta_stars.zip(c.elapsed_minutes));
   let time=m.checked.and_then(|c|c.last_push).map(|d|d.timestamp()).or_else(||m.pushed.and_then(|x|NaiveDate::parse_from_str(x,"%Y-%m-%d").ok()?.and_hms_opt(0,0,0).map(|x|x.and_utc().timestamp())));
   let clamp=|n:i64|n.clamp(i32::MIN as i64+1,i32::MAX as i64) as i32;
   let mv=movement.map(|x|format!("{:+} in {} min",x.0,x.1)).unwrap_or_else(||"—".into());
   let evidence=m.checked.map(|c|c.evidence).unwrap_or("Public repository metadata or editorial snapshot, not a live audit.");
   let mut badges=String::new();
   for (k,t) in LABELS{if m.marks&k!=0{let _=write!(badges,"<span>{t}</span>");}}
   let public_url=if repopulso::repo_ref(&r.url).is_some(){r.url.as_str()}else{""};
   let share=String::from(BASE)+"/?"+&url::form_urlencoded::Serializer::new(String::new()).append_pair("repo",public_url).finish();
   let visible_license=r.license.as_deref().filter(|v|!matches!(*v,"NOASSERTION"|"NONE"|"OTHER")).unwrap_or("Not verified");
   let _=write!(h,r#"<article data-index="{}" data-marks="{}" data-license="{cls}" data-star="{}" data-movement="{}" data-day="{}" data-week="{}" data-latest="{}" data-url="{}" data-name="{}" data-lic="{}"><div class="card-title"><h3><a href="{}">{}</a></h3><span class="score" title="Discovery score">{}/10</span></div><div class="tags">{badges}</div><p class="card-description">{}</p><dl class="desk-stats"><div><dt>Stars</dt><dd>{}</dd></div><div><dt>Measured change</dt><dd>{}</dd></div><div><dt>Last push (UTC)</dt><dd>{}</dd></div></dl><details class="card-evidence"><summary>Evidence and first step</summary><div class="use"><b>What to review first</b><p>{}</p></div><p><b>{}:</b> {}. {}</p><p>{}</p></details><div class="actions"><a href="{}">GitHub / source ↗</a><a class="share-repo" href="{}">Share</a><button type="button" class="save-repo" aria-pressed="false" hidden>Save</button><button type="button" class="compare-repo" aria-pressed="false" hidden>Compare</button></div></article>"#,
     esc(&index),m.marks,r.stars.min(i32::MAX as u64),movement.map(|n|clamp(n.0)).unwrap_or(i32::MIN),m.trend.day.map(|n|clamp(n.stars)).unwrap_or(i32::MIN),m.trend.week.map(|n|clamp(n.stars)).unwrap_or(i32::MIN),time.map(clamp).unwrap_or(i32::MIN),esc(public_url),esc(&r.name),esc(visible_license),
     esc(m.profile.as_deref().unwrap_or(public_url)),esc(&r.name),repopulso::total(r),esc(&r.description),rank::stars(r.stars),esc(&mv),esc(m.pushed.unwrap_or("Not verified")),esc(&own_caution(m)),esc(label),esc(visible_license),esc(caution),esc(evidence),esc(public_url),esc(&share));

 }
 h.push_str(r#"</section><nav class="rp-pagination" hidden aria-label="Result pages"><button id="desk-prev" type="button">Previous</button><span id="desk-page" aria-live="polite"></span><button id="desk-next" type="button">Next</button></nav><details class="rp-about"><summary>How to read this data</summary><p>A push is not a release. Lifetime stars are not momentum. Movement is only shown after two comparable observations. These are sampled repositories, not a full search of GitHub or a license or security audit.</p></details><div class="rp-newsletter"><span>Daily newsletter · coming soon</span><span>No email addresses are collected.</span><a href="/repopulso/feed.xml">Follow via RSS ↗</a></div>"#);
 let js=include_str!("../../../ui/search.js");
 let css=super::app_css();
 let asset_name=|stem:&str,extension:&str,body:&str| {
   use std::hash::{Hash,Hasher};
   let mut h=std::collections::hash_map::DefaultHasher::new();
   body.hash(&mut h);
   format!("{stem}-{:016x}.{extension}",h.finish())
 };
 let script=asset_name("desk","js",js);
 let style=asset_name("desk","css",&css);
 let html=static_shell("RepoPulso","", &h)
     .replace("<section class=\"ranking-hero\"><p class=\"eyebrow\">REPOPULSO / GITHUB PAGES</p><h1>RepoPulso</h1><p></p></section>","")
     .replace("<title>RepoPulso · RepoPulso</title>","<title>RepoPulso · Open-source discovery desk</title><meta name=\"description\" content=\"An hourly GitHub radar for recent activity, hidden gems and older projects worth revisiting.\"><meta name=\"robots\" content=\"index,follow\"><link rel=\"canonical\" href=\"https://alicelabs-llc.github.io/repopulso/\"><link rel=\"alternate\" type=\"application/json\" href=\"/repopulso/data/discovery.json\"><link rel=\"alternate\" type=\"application/rss+xml\" href=\"/repopulso/feed.xml\">")
     .replace("<main id=\"content\">","<main id=\"content\" class=\"utility-desk\">")
     .replace("/repopulso/style.css",&format!("{BASE}/{style}"))
     .replace("</body>",&format!("<script type=\"module\" src=\"{BASE}/{script}\"></script></body>"));
 save(root,"data/discovery.json",&serde_json::to_string_pretty(&json!({"refreshed_at":now,"cadence":"hourly scheduled","source":"Public repository metadata","signals":LABELS,"repositories":rows}))?)?;
 save(root,"search.js",js)?;
 save(root,&script,js)?;
 save(root,&style,&css)?;
 Ok(html)
}
