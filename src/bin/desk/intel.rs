use super::{BASE,Card,Sample,Unified,community,own_caution};
use crate::{save,static_shell};
use chrono::{DateTime,Duration,Utc};
use repopulso::{Repo,esc,license,rank,repo_ref};
use serde::{Deserialize,Serialize};
use serde_json::json;
use std::{collections::BTreeMap,fmt::Write,path::Path};

pub(super) const RETAIN_HOURS:i64=192;
pub(super) const TOPICS:[(&str,&str);7]=[
 ("mcp","MCP"),("agents","Agents"),("automation","Automation"),("accessibility","Accessibility"),
 ("qa","QA"),("development","Development"),("governance","Governance"),
];

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
pub(super) struct Point { pub at:DateTime<Utc>, pub stars:u64 }

#[derive(Debug, Clone, Copy, Serialize)]
pub(super) struct Movement { pub stars:i64, pub elapsed_minutes:i64, pub from:DateTime<Utc>, pub to:DateTime<Utc> }

#[derive(Debug, Clone, Default, Serialize)]
pub(super) struct Trend { pub day:Option<Movement>, pub week:Option<Movement>, pub observations:usize }

pub(super) fn merge(old:Option<&Sample>,at:DateTime<Utc>,stars:u64,pushed:Option<DateTime<Utc>>)->Sample{
 let mut history=old.map_or_else(Vec::new,|p|{
     let mut history=p.history.clone();history.push(Point{at:p.at,stars:p.stars});history
 });
 history.retain(|p|p.at<at&&p.at>=at-Duration::hours(RETAIN_HOURS));
 history.sort_by_key(|p|p.at);history.dedup_by_key(|p|p.at);
 let excess=history.len().saturating_sub(192);history.drain(..excess);
 Sample{at,stars,pushed,history}
}

fn plot(s:&Sample)->Vec<Point>{
 let mut p=s.history.clone();p.retain(|x|x.at<s.at);p.push(Point{at:s.at,stars:s.stars});p
}
fn estimate(s:&Sample,hours:i64,tolerance:i64)->Option<Movement> {
 let desired=hours*60;
 let (before,elapsed)=s.history.iter().filter_map(|p|{
    let span=s.at.signed_duration_since(p.at).num_minutes();
    ((span-desired).abs()<=tolerance && span>0).then_some((p,span))
 }).min_by_key(|(_,span)|(*span-desired).abs())?;
 let stars=i64::try_from(s.stars).ok()?.checked_sub(i64::try_from(before.stars).ok()?)?;
 Some(Movement{stars,elapsed_minutes:elapsed,from:before.at,to:s.at})
}
pub(super) fn trend(s:Option<&Sample>,checked:Option<&Card>)->Trend {
 let Some(s)=s else{return Trend::default()};
 let mut t=Trend{observations:plot(s).len(),..Default::default()};
 if checked.is_some_and(|x|x.observed_at==s.at) {
  t.day=estimate(s,24,120);
  t.week=estimate(s,168,480);
 }
 t
}

fn safe(r:&Repo)->Option<(&'static str,String)>{
 let (host,name)=repo_ref(&r.url)?;
 let slug=match host.as_str(){"GitHub"=>"github","GitLab"=>"gitlab","Codeberg"=>"codeberg",_=>return None};
 if !name.eq_ignore_ascii_case(&r.name)||name.split('/').any(|p|p.is_empty()||p=="."||p==".."||p.starts_with('.')) {return None}
 Some((slug,name.to_ascii_lowercase()))
}
pub(super) fn public_key(r:&Repo)->Option<String>{safe(r).map(|(h,n)|format!("{h}/{n}"))}
pub(super) fn url(r:&Repo)->Option<String>{safe(r).map(|(h,n)|format!("{BASE}/repo/{h}/{n}/"))}
fn file(r:&Repo)->Option<String>{safe(r).map(|(h,n)|format!("repo/{h}/{n}/index.html"))}
fn full(r:&Repo)->Option<String>{safe(r).map(|(h,n)|format!("https://{}{}{}",if h=="codeberg" {"codeberg.org"} else if h=="github" {"github.com"} else {"gitlab.com"},"/",n))}
fn readable(m:Option<Movement>)->String{
 m.map(|x|{let d=x.elapsed_minutes;format!("{:+} · {}h {:02}m observed",x.stars,d/60,d%60)}).unwrap_or_else(||"No comparable baseline".into())
}

fn chart(p:&[Point])->String{
 if p.is_empty(){return "<p>No independently verified star observations have been collected for this repository.</p>".into()}
 let mut out=String::new();
 if p.len()>=2{
  let first=p[0].at.timestamp();let span=(p[p.len()-1].at.timestamp()-first).max(1);
  let min=p.iter().map(|x|x.stars).min().unwrap_or(0);let max=p.iter().map(|x|x.stars).max().unwrap_or(min);
  let range=(max-min).max(1) as f64;
  out.push_str(r#"<svg class="rp-history-chart" viewBox="0 0 640 136" role="img" aria-label="Observed star counts across time; points only, no interpolation"><path d="M16 18H624M16 70H624M16 121H624" stroke="currentColor" opacity=".18" fill="none"></path>"#);
  for x in p {
   let hor=16.0+608.0*(x.at.timestamp()-first) as f64/span as f64;
   let vert=116.0-92.0*(x.stars-min) as f64/range;
   let _=write!(out,r#"<circle cx="{hor:.1}" cy="{vert:.1}" r="3" fill="currentColor"><title>{} UTC · {} stars</title></circle>"#,x.at.format("%Y-%m-%d %H:%M"),x.stars);
  }
  out.push_str("</svg><p>Each dot is one GitHub observation. Gaps are not interpolated. Vertical scale is local to this repository.</p>");
 }
 out.push_str(r#"<details open><summary>Recent observations</summary><ul class="rp-observations">"#);
 for x in p.iter().rev().take(12) {
  let _=write!(out,r#"<li><time datetime="{}">{} UTC</time><strong>{} stars</strong></li>"#,x.at.to_rfc3339(),x.at.format("%Y-%m-%d %H:%M"),rank::stars(x.stars));
 }
 out.push_str("</ul></details>");
 out
}

fn small_row(row:&Unified<'_>,description:bool)->String{
 let r=row.repo;
 let href=url(r).or_else(||full(r)).unwrap_or_else(||format!("{BASE}/"));
 let detail=if description{format!("<p>{}</p>",esc(&r.description))}else{String::new()};
 format!(r#"<li><a href="{}">{}</a><span>{} stars</span>{detail}</li>"#,esc(&href),esc(&r.name),rank::stars(r.stars))
}
fn similar<'a>(r:&Repo, rows:&'a [Unified<'a>])->Vec<&'a Unified<'a>>{
 let count=|x:&Unified<'_>|r.features.iter().filter(|t|x.repo.features.contains(*t)&&t.as_str()!="Development").count();
 let mut matches=rows.iter().filter(|x|x.repo.name!=r.name&&count(x)>0&&safe(x.repo).is_some()).collect::<Vec<_>>();
 matches.sort_by(|a,b|count(b).cmp(&count(a)).then_with(||repopulso::total(b.repo).cmp(&repopulso::total(a.repo))).then_with(||a.repo.name.cmp(&b.repo.name)));
 matches.truncate(4);matches
}

fn page_row(row:&Unified<'_>,points:&[Point],rows:&[Unified<'_>])->String{
 let r=row.repo;let (_,label,caution)=license(r.license.as_deref());
 let mut content=format!(r#"<section class="rp-feature"><div class="pair-links"><a href="{}">Open source repository ↗</a><a href="{BASE}/momentum/">Momentum leaderboard ↗</a></div><dl class="desk-stats"><div><dt>Lifetime stars in the displayed snapshot</dt><dd>{}</dd></div><div><dt>~24h gain</dt><dd>{}</dd></div><div><dt>~7d gain</dt><dd>{}</dd></div><div><dt>Last push (UTC)</dt><dd>{}</dd></div></dl></section><section class="compare"><h2>Evidence and next step</h2><p>{}</p><p><strong>{}:</strong> {}. {}</p></section><section class="compare"><h2>Star history</h2>{}</section>"#,
 esc(&full(r).unwrap_or_default()),rank::stars(r.stars),esc(&readable(row.trend.day)),esc(&readable(row.trend.week)),
 esc(row.pushed.unwrap_or("Not verified")),esc(&own_caution(row)),esc(label),esc(r.license.as_deref().unwrap_or("Not verified")),esc(caution),chart(points));
 let related=similar(r,rows);
 if !related.is_empty(){
  content.push_str(r#"<section class="compare"><h2>Related repositories</h2><p>Shared discovery topics, not drop-in replacements. Check license, dependencies and interface before adopting.</p><ul class="rp-observations">"#);
  for x in related{content.push_str(&small_row(x,true));}content.push_str("</ul></section>");
 }
 if let Some(k)=public_key(r){content.push_str(&community::profile(&k));}
 community::wire(static_shell(&r.name,&r.description,&content))
}

pub(super) fn publish(root:&Path,now:DateTime<Utc>,rows:&[Unified<'_>],samples:&BTreeMap<String,Sample>)->std::io::Result<()>{
 let mut series=BTreeMap::new();
 for row in rows{
  if let Some(path)=file(row.repo){
   let key=row.repo.name.to_ascii_lowercase();let sample=samples.get(&key);let timeline=sample.map(plot).unwrap_or_default();
   save(root,&path,&page_row(row,&timeline,rows))?;
   if let Some(u)=url(row.repo) {
    series.insert(u,json!({"url":row.repo.url,"repository":row.repo.name,"trend":row.trend,"points":timeline}));
   }
  }
 }
 let mut body=format!(r#"<section class="rp-feature"><h2>What is actually growing?</h2><p>Measures compare two observed GitHub star counts around 24 hours or 7 days apart. We show the actual span, require a current verification, and never estimate a missing baseline.</p><a href="{BASE}/data/momentum.json">Download observations ↗</a></section>"#);
 for (label,period) in [("~24 hours",0),("~7 days",1)] {
  let get=|row:&Unified<'_>|if period==0{row.trend.day}else{row.trend.week};
  let mut measured=rows.iter().filter(|x|get(x).is_some()).collect::<Vec<_>>();
  measured.sort_by(|a,b|get(b).unwrap().stars.cmp(&get(a).unwrap().stars).then_with(||a.repo.name.cmp(&b.repo.name)));
  let _=write!(body,"<section class=\"compare\"><h2>{label}</h2><p>{} repositories with comparable observations in this build.</p>",measured.len());
  if measured.is_empty(){body.push_str("<p>Collecting data. No comparable baseline yet.</p>");}
  else{
   body.push_str(r#"<ol class="rp-observations">"#);
   for x in measured.into_iter().take(25){
    if let Some(path)=url(x.repo){let _=write!(body,r#"<li><a href="{}">{}</a><strong>{}</strong></li>"#,esc(&path),esc(&x.repo.name),esc(&readable(get(x))));}
   }
   body.push_str("</ol>");
  }
  body.push_str("</section>");
 }
 save(root,"momentum/index.html",&static_shell("Momentum","Observed changes, never inferred from age or lifetime stars.",&body))?;
 let mut topics=String::from(r#"<div class="rp-plan-grid">"#);
 for (slug,label) in TOPICS{
  let matches=rows.iter().filter(|x|x.repo.features.iter().any(|s|s==label)).collect::<Vec<_>>();
  let _=write!(topics,r#"<section><h2><a href="{BASE}/topics/{slug}/">{label}</a></h2><p>{} sampled repositories</p></section>"#,matches.len());
  let mut list=String::from(r#"<section class="compare"><ul class="rp-observations">"#);
  for r in matches{list.push_str(&small_row(r,true))}list.push_str("</ul></section>");
  if !list.contains("<li>"){list="<p>No repositories from this topic in the current sample.</p>".into()}
  save(root,&format!("topics/{slug}/index.html"),&static_shell(label,"A topic index from the current editorial snapshot.",&list))?;
 }
 topics.push_str("</div>");
 save(root,"topics/index.html",&static_shell("Topics","Browse by what repositories help you do, not only by star count.",&topics))?;
 save(root,"data/momentum.json",&json!({"refreshed_at":now,"cadence":"hourly scheduled","baseline_tolerance_minutes":{"day":120,"week":480},"repositories":series}).to_string())?;
 Ok(())
}
#[cfg(test)]
mod tests {
 use super::*;
 fn at(s:&str)->DateTime<Utc>{s.parse().unwrap()}
 #[test] fn historic_windows_require_real_nearby_measurements(){
  let old=merge(None,at("2026-12-14T22:15:00Z"),9,None);
  let day=merge(Some(&old),at("2026-12-20T22:15:00Z"),12,None);
  let now=merge(Some(&day),at("2026-12-21T22:10:00Z"),11,None);
  assert_eq!(estimate(&now,24,120).unwrap().stars,-1);
  assert_eq!(estimate(&now,168,480).unwrap().stars,2);
  assert_eq!(estimate(&now,24,120).unwrap().elapsed_minutes,1435);
  let late=merge(Some(&now),at("2026-12-23T22:10:00Z"),30,None);
  assert!(estimate(&late,24,120).is_none());
  assert!(trend(Some(&now),None).day.is_none());
 }
 #[test] fn charts_never_pad_missing_observations(){
  let one=merge(None,at("2026-12-21T22:10:00Z"),10,None);
  assert_eq!(plot(&one).len(),1);assert!(!chart(&plot(&one)).contains("<circle"));
  let two=merge(Some(&one),at("2026-12-21T23:10:00Z"),10,None);
  assert_eq!(chart(&plot(&two)).matches("<circle").count(),2);
 }
}
