use super::{Unified,intel};
use crate::{save,static_shell};
use repopulso::esc;

const UI:&str=r#"<section class="compare rp-community" aria-labelledby="community-heading" data-community="__REPO__">
<h2 id="community-heading">Community verdict</h2>
<p>GitHub stars are not customer satisfaction. Share what happened when you used the project. Community votes do not affect editorial scores or sponsored placements.</p>
__SELECT__
<dl id="community-counts" class="rp-community-counts" hidden><div><dt>Useful</dt><dd id="community-positive">—</dd></div><div><dt>Mixed</dt><dd id="community-mixed">—</dd></div><div><dt>Not useful</dt><dd id="community-negative">—</dd></div></dl>
<p id="community-status" role="status">Choose a repository to read community feedback.</p>
<noscript><p>JavaScript is required to load feedback or submit a vote.</p></noscript>
<section aria-labelledby="community-reviews-heading"><h3 id="community-reviews-heading">Published reviews</h3><div id="community-reviews"></div></section>
<form id="community-form"><fieldset disabled>
<legend>Your firsthand experience</legend>
<p>One vote per browser per repository. Results are not verified customer counts. Written feedback is reviewed before publication. No names, emails, links or personal information.</p>
<label>Overall verdict<select id="community-verdict" required><option value="">Choose a verdict</option><option value="positive">Useful</option><option value="mixed">Mixed</option><option value="negative">Not useful</option></select></label>
<label class="rp-check"><input id="community-firsthand" type="checkbox" required> I tried or used this project.</label>
<details><summary>Add a balanced written review</summary><label>How did you use it?<select id="community-usage"><option value="">Choose a context</option><option value="evaluated">Tested or evaluated it</option><option value="personal">Used on a personal project</option><option value="team">Used with a team</option></select></label>
<div class="rp-review-fields"><label>What worked?<textarea id="community-works" rows="3" maxlength="400"></textarea></label><label>What did not work or needs improvement?<textarea id="community-fails" rows="3" maxlength="400"></textarea></label></div>
<p>Use 8–400 characters in each field. Describe reproducible experience rather than personal attacks.</p>
<button type="submit" value="review">Submit vote and review</button></details>
<div class="pair-links"><button type="submit" value="vote">Save or update vote</button><button type="button" id="community-remove">Withdraw my vote and review</button></div>
</fieldset></form><p><a href="/repopulso/privacy/#community-privacy">How feedback data is used</a></p></section>"#;

fn widget(repo: &str,picker:&str)->String {UI.replace("__REPO__",&esc(repo)).replace("__SELECT__",picker)}
pub(super) fn profile(repo:&str)->String{widget(repo,"")}
pub(super) fn wire(html:String)->String{
 html.replace("</body>",r#"<script type="module" src="/repopulso/community-v1.js"></script></body>"#)
}
pub(super) fn board(root:&std::path::Path,rows:&[Unified<'_>])->std::io::Result<()>{
 use std::fmt::Write;
 let mut picker=String::from(r#"<label>Repository<select id="community-project"><option value="">Select a repository</option>"#);
 for q in rows{
  if let Some(k)=intel::public_key(q.repo){
   let _=write!(picker,r#"<option value="{}">{}</option>"#,esc(&k),esc(&q.repo.name));
  }
 }
 picker.push_str("</select></label>");
 save(root,"community/index.html",&wire(static_shell("Community Feedback","Votes and balanced reviews from people who tried the projects. Separate from GitHub stars and paid placement.",&widget("",&picker))))?;
 save(root,"community-v1.js",include_str!("../../../ui/community.js"))?;
 Ok(())
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn separates_vote_and_opinion(){
  let h=profile("github/alicelabs-llc/repopulso");
  assert!(h.contains("data-community=\"github/alicelabs-llc/repopulso\""));
  assert!(h.contains("What worked?")&&h.contains("What did not work"));
  assert!(h.contains("reviewed before publication")&&h.contains("fieldset disabled"));
  assert!(!h.contains("Verified customer"));
 }
}
