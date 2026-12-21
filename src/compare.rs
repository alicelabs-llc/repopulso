use crate::{Repo,esc,license,match_score,total,repo_ref};
use crate::rank::{Ranked,stars};
use std::fmt::Write;
#[derive(Clone,Debug)]
pub struct Facts{pub repo:Repo,pub created:Option<String>,pub pushed:Option<String>,pub observed:Option<String>,pub source:String}
impl From<Ranked> for Facts {fn from(r:Ranked)->Self{Self{repo:r.repo,created:Some(r.created),pushed:r.last_push,observed:Some(r.observed),source:"Ranked public snapshot".into()}}}
pub fn same(a:&Repo,b:&Repo)->bool{a.host.eq_ignore_ascii_case(&b.host)&&a.name.eq_ignore_ascii_case(&b.name)}
pub fn pair_href(a:&str,b:&str)->String{
 let q=url::form_urlencoded::Serializer::new(String::new()).append_pair("a",a).append_pair("b",b).finish();format!("/compare?{q}")
}
fn repo_card(h:&mut String,f:&Facts,short:&str) {
 let r=&f.repo;let (class,tag,why)=license(r.license.as_deref());
 let url=if repo_ref(&r.url).is_some(){&r.url}else{"#"};
 let _=write!(h,r#"<article class="pair-card"><p class="eyebrow">{short} · {}</p><h2><a href="{}">{}</a></h2><p>{}</p><dl><div><dt>Lifetime stars</dt><dd>{}</dd></div><div><dt>Created</dt><dd>{}</dd></div><div><dt>Last push</dt><dd>{}</dd></div><div><dt>Observed</dt><dd>{}</dd></div></dl><div class="risk {}"><b>{}</b><p>{}</p><p>{}</p></div><p class="evidence"><b>Evidence:</b> {}. No code was executed.</p><p><b>Topics:</b> {}</p><p><b>First review:</b> {}</p></article>"#,
   esc(&r.host),esc(url),esc(&r.name),esc(&r.description),stars(r.stars),esc(f.created.as_deref().unwrap_or("Not verified")),esc(f.pushed.as_deref().unwrap_or("Not verified")),esc(f.observed.as_deref().unwrap_or("Not recorded")),class,esc(r.license.as_deref().unwrap_or("License not verified")),tag,why,esc(&f.source),esc(&r.features.join(", ")),esc(&r.practical));
}
pub fn page(a:&str,b:&str,f:Option<&Facts>,g:Option<&Facts>)->String{
 let mut h=format!(r##"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>Compare repositories · RepoPulso</title><link rel="stylesheet" href="/style.css"></head><body><a class="skip" href="#compare">Skip to comparison</a><header><nav aria-label="Navigation"><a href="/" class="brand"><i>◉</i> repo<span>pulso</span></a><div><a href="/">Daily Pulse</a><a href="/weekly">Best of the Week</a><a href="/hall-of-fame">Hall of Fame</a><a href="/compare" aria-current="page">Compare</a></div></nav></header><main><section id="compare" class="ranking-hero"><p class="eyebrow">DECISION GUIDE · PUBLIC METADATA</p><h1>Compare repositories</h1><p>Put two public repositories side by side. See where they overlap, which topics each adds, what is verified, and what needs a license review.</p></section><form method="get" action="/compare" class="pair-form"><label>Repository A<input name="a" type="url" maxlength="270" required placeholder="https://github.com/owner/project" value="{}"></label><label>Repository B<input name="b" type="url" maxlength="270" required placeholder="https://gitlab.com/owner/project" value="{}"></label><button class="cta">Compare</button></form>"##,esc(a),esc(b));
 let example=pair_href("https://github.com/eddyflores100-lang/alicelabs-core","https://github.com/Daniel-Ve/cadenca");
 let _=write!(h,"<p class=\"pair-example\"><a href=\"{}\">Try AliceLabs Core vs. Cadenca ↗</a> · No account required; no repository URL is saved to a profile.</p>",esc(&example));
 if a.is_empty()||b.is_empty(){h.push_str("<div class=\"flag\">Paste two direct public GitHub, GitLab, or Codeberg URLs. Private repositories, credentials, and branch URLs are not accepted.</div>");}
 else if let (Some(x),Some(y))=(f,g){
  if same(&x.repo,&y.repo){h.push_str("<div class=\"flag\" role=\"status\">These links point to the same repository. Choose two different projects.</div>");}
  else{
   let (n,s,oa)=match_score(&x.repo,&y.repo);let (_,_,ob)=match_score(&y.repo,&x.repo);
   let _=write!(h,"<section class=\"pair-summary\"><p class=\"eyebrow\">READ THE SIGNAL, NOT JUST THE SCORE</p><h2>{} topic overlap</h2><dl><div><dt>Shared topics</dt><dd>{}</dd></div><div><dt>Only in A’s metadata</dt><dd>{}</dd></div><div><dt>Only in B’s metadata</dt><dd>{}</dd></div></dl><p>This is an overlap of curated topics, not of APIs or files. Missing topics can simply be undocumented. A high score does not mean the projects can be merged.</p></section>",n.map(|n|format!("{n}%")).unwrap_or("Unknown".into()), topics(&s),topics(&oa),topics(&ob));
   h.push_str("<div class=\"pair-grid\">");repo_card(&mut h,x,"A");repo_card(&mut h,y,"B");h.push_str("</div>");
   let caution=evaluate_gate(&x.repo,&y.repo);
   let _=write!(h,"<section class=\"compare\"><h2>Before reusing code</h2><p><b>{}</b></p><ol><li>Locate the exact files or packages you would reuse. Check their licenses and notices separately.</li><li>Compare API contracts and maintenance activity; public metadata alone cannot establish compatibility.</li><li>Prototype with non-sensitive fixtures before integrating either project.</li></ol><p>Discovery scores: A {}/10 · B {}/10. Popularity, evidence, and legal clearance are separate signals.</p></section>",caution,total(&x.repo),total(&y.repo));
  }
 }else{
  let missing=if f.is_none()&&g.is_none(){"Neither repository"}else if f.is_none(){"Repository A"}else{"Repository B"};
  let _=write!(h,"<div class=\"flag\" role=\"status\">{missing} could not be verified. Check the direct public URL or try again later. No comparison score was produced.</div>");
  if let Some(x)=f {repo_card(&mut h,x,"A");} if let Some(y)=g {repo_card(&mut h,y,"B");}
 }
 h.push_str("</main><footer>RepoPulso <span>Public evidence · No third-party code execution · Built with Rust</span></footer></body></html>");h
}
fn topics(v:&[String])->String{if v.is_empty(){"None identified".into()}else{esc(&v.join(", "))}}
pub fn evaluate_gate(a:&Repo,b:&Repo)->&'static str{
 let x=license(a.license.as_deref()).0;let y=license(b.license.as_deref()).0;
 if x=="unknown"||y=="unknown"{"License evidence is missing. Do not copy or merge unless you establish applicable permission."}
 else if x=="copyleft"||y=="copyleft"{"Copyleft obligations may apply. Review how the component will be used and distributed before combining code."}
 else{"License identifiers were reported, but compatibility remains unverified. Check the exact license text, dependencies, and assets."}
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn comparison_urls_are_encoded(){let x=pair_href("https://github.com/a/b","https://gitlab.com/c/d");assert!(x.contains("a=https%3A%2F%2Fgithub.com%2Fa%2Fb"));assert!(x.contains("&b="));}
 #[test]fn blocks_same_repo(){let r=crate::rank::seed().weekly.remove(0);let a=Facts::from(r);let h=page(&a.repo.url,&a.repo.url,Some(&a),Some(&a));assert!(h.contains("same repository"));assert!(!h.contains("100% topic overlap"));}
 #[test]fn honest_missing_license(){let a=crate::initial().repos;assert!(evaluate_gate(&a[0],&a[1]).contains("Do not copy or merge"));}
 #[test]fn escapes_field_values(){let h=page("<script>","",None,None);assert!(!h.contains("<script>"));assert!(h.contains("&lt;script&gt;"));}
}
