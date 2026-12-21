use crate::{Edition,esc,license,total};
use serde_json::{Value,json};
pub const VERSIONS:[&str;4]=["2025-11-25","2025-06-18","2025-03-26","2024-11-05"];
pub const NAMES:[&str;3]=["daily_pulse","compare_repositories","alice_labs_projects"];
const PROJECTS:[(&str,&str,&str);3]=[
 ("RepoPulso","alicelabs-llc/repopulso","Discover promising public repositories and check license clues before reuse."),
 ("AliceLabs Core","eddyflores100-lang/alicelabs-core","AI development workspace with change review and tool approvals."),
 ("Universal Trust Adapter","alicelabs-llc/universal-trust-adapter","Interoperability for supported agent trust credential formats."),
];
pub fn projects()->Value{json!({"affiliation":"First-party AliceLabs LLC selection; separate from editorial rankings.","projects":PROJECTS.map(|(name,repo,summary)|json!({"name":name,"repository":format!("https://github.com/{repo}"),"summary":summary}))})}
fn tool(name:&str,description:&str,properties:Value,required:&[&str])->Value{json!({"name":name,"description":description,"inputSchema":{"type":"object","properties":properties,"required":required,"additionalProperties":false},"annotations":{"readOnlyHint":true,"destructiveHint":false,"idempotentHint":true,"openWorldHint":true}})}
pub fn tools()->Value{json!([
 tool(NAMES[0],"Read the daily edition, discovery score, source coverage and license clues.",json!({"date":{"type":"string","description":"Quito date YYYY-MM-DD."},"query":{"type":"string","maxLength":80},"limit":{"type":"integer","minimum":1,"maximum":12}}),&[]),
 tool(NAMES[1],"Compare two public repository URLs using topics and license metadata, not source code.",json!({"a":{"type":"string","maxLength":270},"b":{"type":"string","maxLength":270}}),&["a","b"]),
 tool(NAMES[2],"List first-party AliceLabs tools, separate from editorial rankings.",json!({}),&[])
])}
pub fn success(id:&Value,result:Value)->Value{json!({"jsonrpc":"2.0","id":id,"result":result})}
pub fn error(id:&Value,code:i32,message:&str)->Value{json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})}
pub fn output(data:Value,failed:bool)->Value{json!({"content":[{"type":"text","text":data.to_string()}],"structuredContent":data,"isError":failed})}
pub fn manifest(origin:&str)->Value{json!({"name":"RepoPulso","provider":"AliceLabs LLC","transport":{"type":"streamable-http","url":format!("{origin}/api/mcp"),"protocol_versions":VERSIONS},"authentication":"none","access":"public read-only","tools":tools(),"projects":format!("{origin}/api/projects"),"guide":format!("{origin}/agents")})}
pub fn daily(e:&Edition,q:&str,limit:usize)->Value{
 let q=q.to_lowercase();
 let results=e.repos.iter().filter(|r|q.is_empty()||format!("{} {} {}",r.name,r.description,r.features.join(" ")).to_lowercase().contains(&q)).take(limit).map(|r|{
 let (state,label,caution)=license(r.license.as_deref());
 json!({"repository":r.name,"url":r.url,"host":r.host,"kind":r.kind,"date":r.published,"summary":r.description,"score":total(r),"stars_lifetime":r.stars,"license":{"id":r.license,"state":state,"label":label,"caution":caution},"topics":r.features,"evidence":r.evidence,"what_to_try":r.practical})
 }).collect::<Vec<_>>();
 json!({"date":e.date,"timezone":"America/Guayaquil","fetched_at":e.fetched_at,"sources":e.sources,"results":results,"scope":"Sampled public metadata; not a security audit or exhaustive coverage."})
}
fn shell(title:&str,body:&str)->String{
 format!(r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>{title} · RepoPulso</title><link rel="stylesheet" href="/style.css"></head><body>{}<main id="content">{body}</main>{}</body></html>"#,crate::view::nav(if title=="For Agents"{"/agents"}else{"/projects"}),crate::view::footer())
}
pub fn guide(origin:&str)->String{
 shell("For Agents",&format!(r#"<section class="ranking-hero"><p class="eyebrow">MCP / PUBLIC READ ACCESS</p><h1>Discovery for agents.</h1><p>Give your agent a reliable starting point for exploring public repositories. No account or installation required.</p></section><section class="compare"><h2>Connect over MCP</h2><p>Add this Streamable HTTP URL to an MCP-compatible client:</p><pre><code>{}/api/mcp</code></pre><div class="pair-links"><a href="/.well-known/mcp.json">Machine-readable manifest</a><a href="/llms.txt">Text guide</a><a href="/api/projects">Project JSON</a></div><ul><li><code>daily_pulse</code>: scored listings and source coverage.</li><li><code>compare_repositories</code>: topic overlap and license cautions.</li><li><code>alice_labs_projects</code>: labeled first-party projects.</li></ul><p>No installs, purchases, stars or GitHub writes through MCP. Catalog metadata is not a security review.</p></section>"#,esc(origin)))
}
pub fn portfolio()->String {
 let cards=PROJECTS.iter().map(|(title,repo,summary)|format!("<article><h2>{}</h2><p>{}</p><div class=\"pair-links\"><a href=\"https://github.com/{repo}\">View on GitHub ↗</a><a href=\"https://github.com/{repo}/stargazers\">Stars on GitHub ↗</a></div></article>",esc(title),esc(summary))).collect::<String>();
 shell("AliceLabs Projects",&format!(r#"<section class="ranking-hero"><p class="eyebrow">FIRST-PARTY PROJECTS</p><h1>Built by AliceLabs.</h1><p>These are our projects, not entries in independent rankings. If one helps you, consider starring it on GitHub.</p></section><section class="cards" aria-label="AliceLabs projects">{cards}</section><p><a href="/api/projects">Project JSON ↗</a></p>"#))
}
#[cfg(test)] mod tests {
 use super::*;
 #[test]fn reads_only(){let m=manifest("https://example.test");assert_eq!(m["transport"]["url"],"https://example.test/api/mcp");assert_eq!(m["tools"].as_array().unwrap().len(),3);assert!(tools().as_array().unwrap().iter().all(|t|t["annotations"]["readOnlyHint"]==true));}
 #[test]fn editorial_separation(){assert!(portfolio().contains("not entries in independent rankings"));assert_eq!(projects()["projects"].as_array().unwrap().len(),3);}
 #[test]fn daily_coverage(){let e=crate::initial();let r=daily(&e,"",1);assert_eq!(r["results"].as_array().unwrap().len(),1);assert_eq!(r["sources"].as_array().unwrap().len(),e.sources.len());}
}
