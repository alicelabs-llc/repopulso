use serde::{Deserialize,Serialize};

#[derive(Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Submission {
    action:String,
    repo:String,
    key:String,
    #[serde(default)] verdict:Option<String>,
    #[serde(default)] works:Option<String>,
    #[serde(default)] fails:Option<String>,
    #[serde(default)] usage:Option<String>,
    #[serde(default)] firsthand:bool,
}

fn repo_key(s:&str)->bool{
    if s.len()>220 || s!=s.to_ascii_lowercase(){return false}
    let p=s.split('/').collect::<Vec<_>>();
    let len=p.len();
    let count=match p.first().copied(){Some("github"|"codeberg")=>len==3,Some("gitlab")=> (3..=7).contains(&len),_=>false};
    count&&p[1..].iter().all(|x|!x.is_empty()&&x.len()<=75&&!x.starts_with('.')&&x.bytes().all(|b|b.is_ascii_alphanumeric()||b"_.-".contains(&b)))
}
fn safe_text(s:String)->Result<String,&'static str>{
    let t=s.trim();
    if !(8..=400).contains(&t.chars().count()){return Err("Write 8–400 characters in both feedback fields.")}
    if t.chars().any(|c|c.is_control()||matches!(c,'\u{200b}'..='\u{200f}'|'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')){
        return Err("Keep each feedback field on one line.");
    }
    let l=t.to_ascii_lowercase();
    if t.contains(['@','<','>'])||l.contains("://")||l.contains("www.")||t.split_whitespace().any(|w|w.bytes().filter(u8::is_ascii_digit).count()>=8){
        return Err("Leave out links, email addresses and personal information.");
    }
    Ok(t.into())
}
fn validate(buf:&[u8])->Result<Submission,&'static str>{
    let mut s:Submission=serde_json::from_slice(buf).map_err(|_|"Invalid submission.")?;
    if !repo_key(&s.repo) {return Err("Choose a repository in RepoPulso.")}
    if s.key.len()!=48||!s.key.bytes().all(|x|x.is_ascii_hexdigit()&&!x.is_ascii_uppercase()){return Err("This browser does not have a valid voting key.")}
    match s.action.as_str(){
        "remove"=>{if s.verdict.is_some()||s.works.is_some()||s.fails.is_some()||s.usage.is_some(){return Err("Invalid removal.")}},
        "vote"|"review"=>{
            if !s.firsthand{return Err("Confirm firsthand use before submitting.")}
            if !matches!(s.verdict.as_deref(),Some("positive"|"mixed"|"negative")){return Err("Choose a useful, mixed or not useful verdict.")}
            if s.action=="review"{
                if !matches!(s.usage.as_deref(),Some("evaluated"|"personal"|"team")){return Err("Choose how you used the project.")}
                s.works=Some(safe_text(s.works.take().unwrap_or_default())?);
                s.fails=Some(safe_text(s.fails.take().unwrap_or_default())?);
            }else if s.works.is_some()||s.fails.is_some()||s.usage.is_some(){return Err("Use the review action for written feedback.")}
        },
        _=>return Err("Unknown action.")
    }
    Ok(s)
}

#[cfg(target_arch="wasm32")]
mod wire {
    use super::*;
    use std::cell::RefCell;
    thread_local!{
      static INPUT:RefCell<Vec<u8>>=const{RefCell::new(Vec::new())};
      static OUTPUT:RefCell<Vec<u8>>=const{RefCell::new(Vec::new())};
    }
    #[unsafe(no_mangle)] pub extern "C" fn voice_input(n:usize)->*mut u8{
        if n==0||n>8192{return std::ptr::null_mut()}
        INPUT.with(|v|{let mut v=v.borrow_mut();v.resize(n,0);v.as_mut_ptr()})
    }
    #[unsafe(no_mangle)] pub extern "C" fn voice_validate()->*const u8{
        let data=INPUT.with(|b|match validate(&b.borrow()){
           Ok(s)=>serde_json::to_vec(&s).unwrap_or_default(),
           Err(e)=>serde_json::to_vec(&serde_json::json!({"error":e})).unwrap_or_default()
        });
        OUTPUT.with(|b|{let mut b=b.borrow_mut();*b=data;b.as_ptr()})
    }
    #[unsafe(no_mangle)] pub extern "C" fn voice_len()->usize{OUTPUT.with(|b|b.borrow().len())}
}
fn main(){}
#[cfg(test)]
mod tests {
 use super::*;
 fn f()->serde_json::Value{serde_json::json!({"action":"review","repo":"github/alicelabs-llc/repopulso","key":"ab".repeat(24),"verdict":"mixed","firsthand":true,"usage":"evaluated","works":"Clear documentation","fails":"Installing took longer"})}
 #[test]fn accepts_balanced_firsthand_opinion(){
   let x=validate(&serde_json::to_vec(&f()).unwrap()).unwrap();
   assert_eq!(x.verdict.as_deref(),Some("mixed"));assert_eq!(x.fails.as_deref(),Some("Installing took longer"));
 }
 #[test]fn rejects_missing_con_and_personal_data(){
   for t in ["","Visit https://example.test","me@example.test","<b>comments</b>"] {
    let mut x=f();x["fails"]=t.into();assert!(validate(&serde_json::to_vec(&x).unwrap()).is_err());}
   let mut x=f();x["firsthand"]=false.into();assert!(validate(&serde_json::to_vec(&x).unwrap()).is_err());
 }
 #[test]fn rejects_unknown_and_invalid_id(){
   let mut x=f();x["state"]="approved".into();assert!(validate(&serde_json::to_vec(&x).unwrap()).is_err());
   assert!(!repo_key("github/alice/../secret"));assert!(repo_key("gitlab/team/tool/pkg"));
 }
}
