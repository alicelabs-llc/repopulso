use chrono::{DateTime, FixedOffset, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use url::Url;
#[cfg(target_arch = "wasm32")] mod service;
pub mod view;
pub mod rank;
pub mod compare;
pub mod agents;
pub mod legal;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Repo { pub name:String, pub host:String, pub url:String, pub published:String, pub kind:String, pub description:String, pub license:Option<String>, pub stars:u64, pub features:Vec<String>, pub evidence:String, pub practical:String, pub reviewed:bool }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Edition { pub date:String, pub fetched_at:String, pub repos:Vec<Repo>, pub sources:Vec<Source>, pub initial:bool }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Source{pub host:String,pub status:String,pub count:usize}
pub fn clean(s:&str,n:usize)->String { s.chars().filter(|c|!c.is_control()).take(n).collect::<String>().trim().to_owned() }
pub fn esc(s:&str)->String { s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&#39;") }
pub fn local_day(ms:i64)->NaiveDate { DateTime::<Utc>::from_timestamp_millis(ms).unwrap_or_default().with_timezone(&FixedOffset::west_opt(18000).unwrap()).date_naive() }
pub fn cutoff(d:NaiveDate)->String { format!("{d}T05:00:00Z") }
pub fn in_day(s:&str,d:NaiveDate)->bool { DateTime::parse_from_rfc3339(s).map(|t|local_day(t.timestamp_millis())==d).unwrap_or(false) }
pub fn feature_set(text:&str)->Vec<String>{
 let t=text.to_lowercase();
 [("MCP", &["mcp","model context protocol"][..]),("Agents",&["agent","agente","orchestrat"]),("Automation",&["automati","workflow","webhook","n8n"]),("QA",&["test","qa ","playwright","code review"]),("Data",&["data","analytics","datos","pdf","ocr"]),("Development",&["developer","coding","framework","library","sdk","rust"]),("3D",&["3d","blender","godot","roblox"]),("Media",&["video","audio","image","comfyui"]),("Commerce",&["shopify","commerce","storefront"]),("Accessibility",&["accessib","wcag","a11y"]),("Governance",&["approval","audit","policy","permissions"])]
 .iter().filter(|(_,keys)|keys.iter().any(|k|t.contains(k))).map(|(label,_)|label.to_string()).collect()
}
pub fn license(l:Option<&str>)->(&'static str,&'static str,&'static str){
 let id=l.unwrap_or("").trim().to_uppercase();
 if matches!(id.as_str(), ""|"NOASSERTION"|"OTHER"|"NONE"|"UNLICENSED") { return ("unknown","License not verified","Do not assume permission to reuse. Check LICENSE. If no license applies, get permission before copying or merging."); }
 if matches!(id.as_str(),"MIT"|"APACHE-2.0"|"BSD-2-CLAUSE"|"BSD-3-CLAUSE"|"ISC"|"ZLIB"){return("permissive","Permissive license reported","Check attribution, notices, dependencies, models, and assets. Compatibility has not been verified.");}
 if ["GPL-","AGPL-","LGPL-","MPL-","EUPL-"].iter().any(|p|id.starts_with(p)){return("copyleft","License obligations to review","Check whether distribution or network use triggers obligations and how they apply to your combination. This is not legal advice.");}
 ("review","License needs review","Check the full license text, version, and compatibility with the target repository.")
}
pub fn score(r:&Repo)->[u8;4]{
 [1 + u8::from(!r.description.is_empty()) + u8::from(r.reviewed), if r.stars>=20{2}else if r.stars>0 {1}else{0},r.features.len().min(3) as u8, match license(r.license.as_deref()).0{"permissive"=>2,"unknown"=>0,_=>1}]
}
pub fn total(r:&Repo)->u8{score(r).iter().sum()}
pub fn match_score(a:&Repo,b:&Repo)->(Option<usize>,Vec<String>,Vec<String>){
 let aa:BTreeSet<_>=a.features.iter().collect();let bb:BTreeSet<_>=b.features.iter().collect();let union=aa.union(&bb).count();let same=aa.intersection(&bb).map(|s|(*s).clone()).collect::<Vec<_>>();let other=aa.difference(&bb).map(|s|(*s).clone()).collect();
 ((union>0).then(|| (same.len()*100+union/2)/union),same,other)
}
pub fn repo_ref(s:&str)->Option<(String,String)>{
 let u=Url::parse(s.trim()).ok()?; if u.scheme()!="https"||!u.username().is_empty()||u.password().is_some()||u.port().is_some()||u.query().is_some()||u.fragment().is_some(){return None}
 let f=match u.host_str()?{"github.com"=>"GitHub","gitlab.com"=>"GitLab","codeberg.org"=>"Codeberg",_=>return None};
 let v=u.path().trim_matches('/').split('/').collect::<Vec<_>>();
 if v.len()<2||v.len()>if f=="GitLab"{6}else{2}||v.iter().any(|s|matches!(*s,""|"."|".."|"-")||s.len()>75||!s.bytes().all(|c|c.is_ascii_alphanumeric()||b"-_.".contains(&c))){return None}
 Some((f.to_owned(),v.join("/").trim_end_matches(".git").to_owned()))
}
pub fn useful(r:&Repo)->bool {
 if r.reviewed || r.kind=="release" {return true}
 let n=r.name.to_lowercase();let d=r.description.trim().to_lowercase();
 r.description.chars().count()>=24 && !r.features.is_empty() &&
 !["e2e-test","e2e-sandbox","security-policy-project","pipeline-exec-policy","/imgtest","/test-project"].iter().any(|v|n.contains(v)) &&
 !["automatically generated","my awesome project","test fixture","demo placeholder","sample repository","project with repository"].iter().any(|v|d.contains(v))
}
pub fn dedup(rows:&mut Vec<Repo>){
 rows.sort_by_key(|r|std::cmp::Reverse((total(r),r.reviewed,r.stars)));
 let mut seen=BTreeSet::new(); rows.retain(|r| seen.insert((r.name.to_ascii_lowercase(),r.kind.clone(),r.published.chars().take(10).collect::<String>())));
}
pub fn initial()->Edition { serde_json::from_str(include_str!("seed.json")).expect("seed checked by test") }
#[cfg(test)] mod tests {use super::*;
#[test]fn seeds(){let s=initial();assert_eq!(s.repos.len(),3);assert!(s.repos.iter().all(|r|total(r)<=10));}
#[test]fn copyright(){assert_eq!(license(None).0,"unknown");assert_eq!(license(Some("AGPL-3.0-only")).0,"copyleft");assert_eq!(license(Some("MIT")).0,"permissive");}
#[test]fn validate(){assert!(repo_ref("https://github.com/alicelabs-llc/marketnow").is_some());assert!(repo_ref("https://github.com.evil.test/a/b").is_none());assert!(repo_ref("https://user@github.com/a/b").is_none());assert!(repo_ref("https://github.com/a/b/issues").is_none());assert!(repo_ref("https://github.com/a%2Fb/c").is_none());}
#[test]fn date(){let d=NaiveDate::from_ymd_opt(2026,12,21).unwrap();assert!(in_day("2026-12-21T05:00:00Z",d));assert!(!in_day("2026-12-21T04:59:59Z",d));assert_eq!(cutoff(d),"2026-12-21T05:00:00Z");}
#[test]fn similarity(){let mut a=initial().repos;let b=a.pop().unwrap();assert!(match_score(&a[0],&b).0.unwrap()<100); let mut empty=b.clone();empty.features.clear();assert_eq!(match_score(&empty,&empty).0,None);}
#[test]fn reasonable_html(){let q=esc("<script>&\"'");assert!(!q.contains('<'));let h=view::page(&initial(),&[],Default::default(),None);assert!(h.contains("How does it compare"));assert!(h.contains("/feed.xml"));}
}
