use std::fmt::Write;
use repopulso::esc;
use super::super::PREFIX;

const GROUPS: &[(&str, &[(&str, &str, &str)])] = &[
 ("Discover", &[("", "Overview", "grid"), ("pulse/", "Hourly Pulse", "pulse"), ("topics/", "Browse Topics", "folder"), ("daily/", "New Today", "sun"), ("rising/", "Rising Stars", "trend"), ("gems/", "Hidden Gems", "diamond"), ("revival/", "Revival Watch", "clock")]),
 ("Rankings", &[("momentum/", "Momentum 24h / 7d", "trend"), ("weekly/", "Best of the Week", "bars"), ("hall-of-fame/", "Hall of Fame", "star")]),
 ("Workspace", &[("?view=saved", "Saved Repositories", "bookmark"), ("?view=compare", "Compare Repositories", "compare")]),
 ("Community", &[("community/", "Votes & Reviews", "star")]),
 ("Promotions", &[("sponsored/", "Sponsored Spotlight", "star"), ("promote/", "Promote Your Repo", "trend")]),
 ("Resources", &[("agents/", "Connect an Agent", "code"), ("projects/", "AliceLabs Projects", "folder"), ("submit/", "Submit a Repo", "arrow")]),
];

fn icon(name: &str) -> String {
 let d = match name {
 "grid"=>"M3 3h7v7H3zm11 0h7v7h-7zM3 14h7v7H3zm11 0h7v7h-7z",
 "pulse"=>"M2 12h5l3-8 4 16 3-8h5", "sun"=>"M12 2v3m0 14v3M2 12h3m14 0h3M5 5l2 2m10 10 2 2m0-14-2 2M7 17l-2 2 M12 8a4 4 0 1 0 0 8 4 4 0 1 0 0-8",
 "trend"=>"M3 18l7-7 4 4 7-8m-6 0h6v6", "diamond"=>"M12 3l9 8-9 10-9-10zM3 11h18",
 "clock"=>"M3 12a9 9 0 1 1 9 9m-9-9V6m0 6h6m3-5v5l4 2", "bars"=>"M5 20V11m7 9V4m7 16v-7",
 "star"=>"m12 3 3 6 6.6 1-4.8 4.6 1.1 6.4-5.9-3-5.9 3 1.1-6.4L2.4 10 9 9z",
 "bookmark"=>"M6 3h12v18l-6-4-6 4z","compare"=>"M4 7h16l-4-4M20 17H4l4 4", "code"=>"m8 6-6 6 6 6m8-12 6 6-6 6m-2-15-4 18",
 "folder"=>"M3 6h7l2 3h9v11H3z","menu"=>"M3 6h18M3 12h18M3 18h18", _=>"M6 18 18 6m-10 0h10v10" };
 format!(r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="{d}"/></svg>"#)
}

fn menu(path: &str) -> String {
 let mut out = String::from(r#"<nav class="rp-menu" aria-label="Workspace navigation">"#);
 for (label, entries) in GROUPS {
  let _ = write!(out, r#"<div class="rp-nav-group"><p>{}</p>"#, label);
  for (href, title, symbol) in *entries {
   let active = if *href == path {r#" aria-current="page""#} else {""};
   let id = if href.is_empty() {"overview"} else if *href=="?view=saved" {"saved"} else if *href=="?view=compare" {"compare"} else {""};
   let _ = write!(out,r#"<a href="{PREFIX}/{href}"{active} data-workspace="{id}">{}<span>{title}</span></a>"#,icon(symbol));
  }
  out.push_str("</div>");
 }
 out.push_str("</nav>");
 out
}

pub(crate) fn workspace(path: &str, html: &str) -> String {
 let Some(i) = html.find("<body>") else {return html.into()};
 let Some(j) = html[i..].find("<main") else {return html.into()};
 let at = i + j;
 let label = GROUPS.iter().flat_map(|(_,g)|g.iter()).find(|(route,_,_)|*route==path).map(|(_,name,_)|*name).unwrap_or(match path {"compare/"=>"Comparison Guide","submit/"=>"Submit a Repository",_ if path.starts_with("repo/")=>"Repository Profile",_ if path.starts_with("topics/")=>"Topic Index","privacy/"=>"Privacy Policy","terms/"=>"Terms of Use",_=>"Workspace"});
 let navigation=menu(path);
 let brand=format!(r#"<a class="rp-brand" href="{PREFIX}/" aria-label="RepoPulso home"><span class="rp-logo">{}</span><span>RepoPulso<small>OPEN SOURCE RADAR</small></span></a>"#,icon("pulse"));
 let mut out=html[..i].to_owned();
 let _=write!(out,r##"<body class="rp-app"><a class="skip" href="#content">Skip to content</a><div class="rp-layout" data-rp-layout="workspace"><aside class="rp-sidebar">{brand}{navigation}<div class="rp-side-foot"><a href="https://www.alicelabs.site/">AliceLabs LLC {}</a></div></aside><div class="rp-workspace"><header class="rp-topbar"><details class="rp-mobile"><summary>{}<span>Menu</span></summary><div class="rp-mobile-panel">{navigation}</div></details><span class="rp-crumb">RepoPulso <span aria-hidden="true">/</span> <strong data-rp-current>{}</strong></span><div class="rp-links"><a href="{PREFIX}/feed.xml">RSS</a><a href="https://github.com/alicelabs-llc/repopulso">{}<span>GitHub</span></a></div></header>"##,icon("arrow"),icon("menu"),esc(label),icon("star"));
 out.push_str(&html[at..].replacen("</body>","</div></div></body>",1));
 out
}

#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn sidebar_preserves_content_and_selects_the_route() {
   let html=workspace("gems/","<html><body><header>legacy</header><main id=\"content\">data</main><footer>legal</footer></body></html>");
   assert!(!html.contains("legacy"));
   assert!(html.contains("href=\"/repopulso/gems/\" aria-current=\"page\""));
   assert!(html.contains("<footer>legal</footer>"));
   assert!(html.contains("href=\"/repopulso/?view=saved\""));
 }
}
