use crate::{esc,license,score,total,Repo};
use chrono::{NaiveDate,Days};
use serde::{Serialize,Deserialize};
use std::fmt::Write;
#[derive(Clone,Serialize,Deserialize)]
pub struct Ranked{
 pub repo:Repo,pub created:String,pub last_push:Option<String>,pub observed:String,
 pub change:Option<i64>,pub span:Option<i64>
}
#[derive(Serialize,Deserialize)]
pub struct Seed{pub weekly:Vec<Ranked>,pub hall:Vec<Ranked>}
pub fn seed()->Seed{serde_json::from_str(include_str!("rank_seed.json")).expect("ranking sources validated")}
pub fn since_week(d:NaiveDate)->NaiveDate{d.checked_sub_days(Days::new(6)).unwrap_or(d)}
pub fn age(row:&Ranked,d:NaiveDate)->Option<i64>{NaiveDate::parse_from_str(&row.created,"%Y-%m-%d").ok().map(|p|(d-p).num_days()).filter(|a|*a>=0)}
pub fn duration(n:i64)->String{if n>=365{let y=n/365;format!("{y} yr {} mo", (n%365)/30)}else if n>=30{format!("{} mo {} d",n/30,n%30)}else{format!("{n} d")}}
pub fn change(a:u64,b:u64,days:i64)->Option<(i64,i64)>{if days<=0{return None}Some((a.min(i64::MAX as u64) as i64-b.min(i64::MAX as u64) as i64,days))}
pub fn sorted(rows:&mut[Ranked],sort:&str){ match sort{
 "momentum"=>rows.sort_by(|a,b|b.change.cmp(&a.change).then_with(||b.repo.stars.cmp(&a.repo.stars))),
 "age"=>rows.sort_by(|a,b|a.created.cmp(&b.created).then_with(||b.repo.stars.cmp(&a.repo.stars))),
 "newest"=>rows.sort_by(|a,b|b.created.cmp(&a.created).then_with(||b.repo.stars.cmp(&a.repo.stars))),
 "score"=>rows.sort_by_key(|r|std::cmp::Reverse((total(&r.repo),r.repo.stars))),
 _=>rows.sort_by_key(|r|std::cmp::Reverse(r.repo.stars)),
}}
pub fn stars(n:u64)->String{let s=n.to_string();let mut d=String::new();for(i,c) in s.chars().enumerate(){if i>0&&(s.len()-i)%3==0{d.push(',')}d.push(c)}d}
pub fn page(scope:&str,date:NaiveDate,rows:&[Ranked],sort:&str,status:&str)->String{
 let hall=scope=="hall";let name=if hall{"Hall of Fame"}else{"Best of the Week"};let route=if hall{"/hall-of-fame"}else{"/weekly"};
 let desc=if hall{"An editorial shortlist of established tools. Lifetime stars measure adoption, not current momentum or fit."}else{"A rolling seven-day selection by creation date, with measured star changes only when a historical baseline exists."};
 let period=if hall{format!("Snapshots through {date}")}else{format!("{} to {} · Quito dates",since_week(date),date)};
 let mut h=format!(r##"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>{name} · RepoPulso</title><link rel="stylesheet" href="/style.css"><link rel="alternate" type="application/rss+xml" href="/feed.xml"></head><body><a class="skip" href="#ranking">Skip to rankings</a><header><nav aria-label="Navigation"><a href="/" class="brand"><i>◉</i> repo<span>pulso</span></a><div><a href="/">Daily Pulse</a><a href="/weekly">Best of the Week</a><a href="/hall-of-fame">Hall of Fame</a><a href="/compare">Compare</a><a href="/feed.xml" class="rss">RSS ↗</a></div></nav></header><main><section class="ranking-hero"><p class="eyebrow">OPEN-SOURCE RADAR · {period}</p><h1>{name}</h1><p>{desc}</p><div class="rank-sources">{}</div></section><section id="ranking"><form action="{route}" class="rank-filter"><label>Rank by <select name="sort">"##,esc(status));
 for(k,v) in [("stars","Lifetime stars"),("momentum","Observed stars gained"),("newest","Newest first"),("age","Longest-running first"),("score","Discovery score")]{let _=write!(h,"<option value=\"{k}\" {}>{v}</option>",if k==sort{"selected"}else{""});}
 h.push_str(r#"</select></label><button class="cta">Apply ranking</button></form><details class="method"><summary>What these rankings measure</summary><p><strong>Lifetime stars</strong> are the actual snapshots, not stars added this week. <strong>Observed growth</strong> is the difference between two daily snapshots within the rolling window; the observed period is shown. A dash means no baseline. <strong>Age</strong> is time since repository creation, not how long it was continuously maintained. <strong>Last push</strong> is an activity signal, not proof of release or quality. The discovery score is separate from these popularity measures. This is a shortlist, not a platform-wide league table.</p></details><ol class="rank-grid">"#);
 for (i,r) in rows.iter().enumerate(){let (_,risk,_)=license(r.repo.license.as_deref());let s=score(&r.repo);let delta=r.change.zip(r.span).map(|(n,d)|format!("{n:+} / {d}d")).unwrap_or("—".into());let _=write!(h,r##"<li class="rank-entry"><div class="rank-index">{:02}</div><div class="rank-info"><div class="meta"><span>{}</span><span>Created {}</span></div><h2><a href="{}">{}</a></h2><p>{}</p><p class="try"><strong>Worth reviewing for:</strong> {}</p><p class="pair-links"><a href="{}">Compare with another repository ↗</a></p><details><summary>Evidence &amp; licensing</summary><p>{}</p><p>{} · {}. Documentation {}/3; signal {}/2; topics {}/3; license {}/2.</p></details></div><dl><div><dt>Stars</dt><dd>{}</dd></div><div><dt>Growth</dt><dd>{}</dd></div><div><dt>Age</dt><dd>{}</dd></div><div><dt>Last push</dt><dd>{}</dd></div><div><dt>Score</dt><dd>{}/10</dd></div><div><dt>Observed</dt><dd>{}</dd></div></dl></li>"##,
 i+1,esc(&r.repo.host),esc(&r.created),esc(&r.repo.url),esc(&r.repo.name),esc(&r.repo.description),esc(&r.repo.practical),esc(&crate::compare::pair_href(&r.repo.url,"")),esc(&r.repo.evidence),esc(r.repo.license.as_deref().unwrap_or("No verified license")),risk,s[0],s[1],s[2],s[3],stars(r.repo.stars),delta,age(r,date).map(duration).unwrap_or("—".into()),esc(r.last_push.as_deref().unwrap_or("—")),total(&r.repo),esc(&r.observed));}
 if rows.is_empty(){h.push_str("<li class=\"empty\">No entries were verified for this window. Check again after the next source refresh.</li>")}
 h.push_str("</ol></section></main><footer>RepoPulso <span>Distinct signals, original sources, and no invented history.</span></footer></body></html>");h
}
#[cfg(test)]mod tests{use super::*;
#[test]fn ranking_data(){let s=seed();assert!(s.weekly.len()>=5);assert!(s.hall.len()>=6);assert!(s.weekly.iter().chain(&s.hall).all(|r|r.change.is_none()&&r.span.is_none()));}
#[test]fn no_fake_growth(){assert_eq!(change(10,8,0),None);assert_eq!(change(10,8,4),Some((2,4)));assert_eq!(change(5,8,1),Some((-3,1)));}
#[test]fn different_sort_orders(){let mut r=seed().hall;sorted(&mut r,"stars");assert!(r.windows(2).all(|x|x[0].repo.stars>=x[1].repo.stars));sorted(&mut r,"age");assert!(r.windows(2).all(|x|x[0].created<=x[1].created));}
#[test]fn week_cutoff(){let d=NaiveDate::from_ymd_opt(2026,12,21).unwrap();assert_eq!(since_week(d).to_string(),"2026-12-15");assert!(page("weekly",d,&seed().weekly,"stars","Verified").contains("Best of the Week"));}
}
