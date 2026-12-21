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
struct Sample { at: DateTime<Utc>, stars:u64, pushed:Option<DateTime<Utc>> }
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
    next.insert(key,Sample{at:now,stars:r.repo.stars,pushed:push});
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
pub fn publish(root:&Path,now:DateTime<Utc>,live:bool)->Result<String,Box<dyn std::error::Error>>{
 let old:BTreeMap<String,Sample>=fs::read(CACHE).ok().and_then(|x|serde_json::from_slice(&x).ok()).unwrap_or_default();
 let mut next=old.clone();next.retain(|_,x|now.signed_duration_since(x.at).num_hours()<4&&x.at<=now);
 let mut ticker=String::from("<section class=\"desk-tape\" aria-label=\"Hourly discovery feeds\">");
 for lane in [Lane::News,Lane::Gems,Lane::Revival] {
  let s=scan(lane,now,live,&old,&mut next);
  let html=static_shell(s.title,s.criteria,&block(&s,now));
  save(root,&format!("{}/index.html",s.slug),&html)?;
  save(root,&format!("data/{}.json",s.slug),&serde_json::to_string_pretty(&json!({"refreshed_at":now,"cadence":"hourly scheduled, not streaming","source":"GitHub public metadata","shelf":s}))?)?;
  let label=if s.succeeded==0{"Source unavailable".into()}else{format!("{} verified",s.rows.len())};
  let _=write!(ticker,"<a href=\"{BASE}/{}/\"><span>{}</span><strong>{}</strong></a>",s.slug,s.title,label);
 }
 ticker.push_str("</section>");
 if live&&!next.is_empty(){fs::create_dir_all(".repopulso-state")?;fs::write(CACHE,serde_json::to_string(&next)?)?;}
 Ok(ticker)
}
#[cfg(test)]mod tests{
 use super::*;
 fn date(t:&str)->DateTime<Utc>{DateTime::parse_from_rfc3339(t).unwrap().with_timezone(&Utc)}
 #[test]fn no_synthetic_momentum(){
  let now=date("2026-12-21T19:10:00Z");assert_eq!(compare(None,now,123,None),(None,None,false));
  let old=Sample{at:date("2026-12-21T18:10:00Z"),stars:125,pushed:Some(date("2026-12-21T18:00:00Z"))};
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
