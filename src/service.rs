use crate::*;
use crate::view::{Comparison,Filters};
use chrono::Days;
use futures::join;
use serde_json::Value;
use worker::*;

fn clock()->i64{worker::js_sys::Date::now() as i64}
fn iso()->String{DateTime::<Utc>::from_timestamp_millis(clock()).unwrap_or_default().to_rfc3339()}
fn headers(r:&mut Response, content:&str)->Result<()>{
 r.headers_mut().set("content-type",content)?;
 r.headers_mut().set("cache-control","no-store")?;
 r.headers_mut().set("x-content-type-options","nosniff")?;
 r.headers_mut().set("referrer-policy","strict-origin-when-cross-origin")?;
 r.headers_mut().set("content-security-policy","default-src 'none'; style-src 'self'; img-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'")?;
 Ok(())
}
fn txt(s:String, ct:&str)->Result<Response>{let mut r=Response::ok(s)?;headers(&mut r,ct)?;Ok(r)}
async fn get(url:&str)->Option<Value>{
 let h=Headers::new();h.set("accept","application/json").ok()?;h.set("user-agent","RepoPulso/0.1 public repository discovery").ok()?;
 let req=Request::new_with_init(url,RequestInit::new().with_headers(h)).ok()?;
 let mut r=Fetch::Request(req).send().await.ok()?; if !(200..300).contains(&r.status_code()){return None}
 r.json::<Value>().await.ok()
}
fn prop<'a>(v:&'a Value,k:&str)->&'a str{v[k].as_str().unwrap_or("")}
fn text_nodes(v:&Value,k:&str)->String{v[k].as_array().map(|a|a.iter().filter_map(Value::as_str).take(30).collect::<Vec<_>>().join(" ")).unwrap_or_default()}
fn template(f:&[String])->String{match f.first().map(String::as_str){
 Some("MCP"|"Agentes")=>"Lee el README, revisa permisos y prueba una tarea de solo lectura con datos sintéticos.",
 Some("QA")=>"Evalúa un caso pequeño y compara resultados con tu prueba habitual.",
 Some("3D"|"Multimedia")=>"Prueba un recurso propio, revisa la licencia de los modelos y mide tiempo y memoria.",
 _=>"Lee la documentación y valida un caso pequeño antes de usarlo.",
 }.into()}
fn map_repo(v:&Value,h:&str,published:&str)->Option<Repo>{
 let (n,link,stars,lic,tags)=match h{
  "GitHub"=>(prop(v,"full_name"),prop(v,"html_url"),v["stargazers_count"].as_u64(),v["license"]["spdx_id"].as_str(),"topics"),
  "GitLab"=>(prop(v,"path_with_namespace"),prop(v,"web_url"),v["star_count"].as_u64(),v["license"]["key"].as_str(),"topics"),
  _=>(prop(v,"full_name"),prop(v,"html_url"),v["stars_count"].as_u64(),None,"topics"),
 };
 if n.is_empty()||repo_ref(link).as_ref().map(|x|x.0.as_str())!=Some(h)||v["fork"].as_bool()==Some(true)||v["empty_repo"].as_bool()==Some(true)||v["archived"].as_bool()==Some(true)||v["mirror"].as_bool()==Some(true)||v["private"].as_bool()==Some(true){return None}
 let desc=clean(prop(v,"description"),460);
 let f=feature_set(&format!("{n} {desc} {} {}",text_nodes(v,tags),prop(v,"language")));
 // Keep the public radar focused on development tooling, not offensive or safety-evasion workflows.
 let relevance=format!("{n} {desc}").to_lowercase();
 if ["jailbreak","malware","exploit","offsec","bypass","phishing","autonomous pentest","red-team agent"].iter().any(|k|relevance.contains(k)){return None}
 let pr=template(&f);
 Some(Repo{name:n.to_owned(),host:h.into(),url:link.to_owned(),published:published.into(),kind:"new".into(),description:desc,license:lic.map(|s|clean(s,50)),stars:stars.unwrap_or(0),features:f,evidence:"Datos de la API pública del repositorio. El README, dependencias y código no se han auditado ni ejecutado.".into(),practical:pr,reviewed:false})
}
async fn gh(d:NaiveDate)->(Vec<Repo>,Source){
 let q=url::form_urlencoded::byte_serialize(format!("created:>={} created:<{} is:public fork:false archived:false stars:>0",cutoff(d),cutoff(d.checked_add_days(Days::new(1)).unwrap_or(d))).as_bytes()).collect::<String>();
 let u=format!("https://api.github.com/search/repositories?q={q}&sort=stars&order=desc&per_page=50");
 let data=get(&u).await; let ok=data.as_ref().and_then(|v|v["items"].as_array()).is_some();
 let rows=data.and_then(|v|v["items"].as_array().cloned()).unwrap_or_default().iter()
 .filter(|v|in_day(prop(v,"created_at"),d)).filter_map(|v|map_repo(v,"GitHub",&d.to_string())).filter(useful).take(15).collect::<Vec<_>>();
 let status=if ok{"Muestra consultada"}else{"Fuente no disponible"};let count=rows.len();(rows,Source{host:"GitHub".into(),status:status.into(),count})
}
async fn gl(d:NaiveDate)->(Vec<Repo>,Source){
 let base="https://gitlab.com/api/v4/projects?visibility=public&archived=false&order_by=created_at&sort=desc&per_page=18&simple=true";
 let one=format!("{base}&search=agent");let two=format!("{base}&search=automation");let three=format!("{base}&search=rust");
 let (a,b,c)=join!(get(&one),get(&two),get(&three));let sets=[a,b,c];
 let ok=sets.iter().any(|v|v.as_ref().and_then(Value::as_array).is_some());
 let mut rows=sets.into_iter().flatten().flat_map(|v|v.as_array().cloned().unwrap_or_default()).filter(|v|in_day(prop(v,"created_at"),d)).filter_map(|v|map_repo(&v,"GitLab",&d.to_string())).filter(useful).collect::<Vec<_>>();
 dedup(&mut rows);rows.truncate(12);
 let count=rows.len();(rows,Source{host:"GitLab".into(),status:if ok{"Muestra consultada"}else{"Fuente no disponible"}.into(),count})
}
async fn cb(d:NaiveDate)->(Vec<Repo>,Source){
 let data=get("https://codeberg.org/api/v1/repos/search?sort=created&order=desc&limit=40&exclusive=true").await;let ok=data.as_ref().and_then(|v|v["data"].as_array()).is_some();
 let rows=data.and_then(|v|v["data"].as_array().cloned()).unwrap_or_default().iter().filter(|v|in_day(prop(v,"created_at"),d)).filter_map(|v|map_repo(v,"Codeberg",&d.to_string())).filter(useful).take(12).collect::<Vec<_>>();
 let count=rows.len();(rows,Source{host:"Codeberg".into(),status:if ok{"Muestra consultada"}else{"Fuente no disponible"}.into(),count})
}
async fn release(repo:&str,d:NaiveDate)->Vec<Repo>{
 let Some(v)=get(&format!("https://api.github.com/repos/{repo}/releases?per_page=4")).await else{return vec![]};
 v.as_array().into_iter().flatten().filter(|x|in_day(prop(x,"published_at"),d)&&x["draft"].as_bool()!=Some(true)).filter_map(|x|{
 let link=prop(x,"html_url"); let base=format!("https://github.com/{repo}");
 if !link.starts_with(&format!("{base}/releases/tag/")) {return None;}
 Some(Repo{name:format!("{repo} · {}",clean(prop(x,"tag_name"),70)),host:"GitHub".into(),url:base,published:d.to_string(),kind:"release".into(),description:format!("Nueva versión {} publicada en un proyecto seguido por la edición.",clean(prop(x,"tag_name"),70)),license:None,stars:0,features:feature_set(prop(x,"body")),evidence:"Fecha y etiqueta verificadas en la API de releases; no se evaluaron los cambios.".into(),practical:"Abrir Releases en el repositorio y comprobar cambios incompatibles antes de actualizar.".into(),reviewed:false})}).collect()
}
#[derive(Deserialize)] struct Row{body:String}
#[derive(Deserialize)] struct DayRow{day:String}
async fn read(env:&Env,d:&str)->Option<Edition>{
 let row=env.d1("DB").ok()?.prepare("SELECT body FROM editions WHERE day=?1").bind(&[d.into()]).ok()?.first::<Row>(None).await.ok()??;serde_json::from_str(&row.body).ok()
}
async fn history(env:&Env)->Vec<String>{
 let mut days=env.d1("DB").ok().map(|d|d.prepare("SELECT day FROM editions ORDER BY day DESC LIMIT 40"));
 let mut out=match days.take(){Some(s)=>s.all().await.ok().and_then(|r|r.results::<DayRow>().ok()).unwrap_or_default().into_iter().map(|r|r.day).collect(),None=>Vec::new()};
 if !out.iter().any(|d|d=="2026-12-21"){out.push("2026-12-21".into())}out.sort_by(|a,b|b.cmp(a));out
}
async fn edition(env:&Env,d:NaiveDate,today:NaiveDate)->Edition{
 let key=d.to_string(); let cached=read(env,&key).await.map(|mut e|{
 let n=e.repos.len();let seed_names=if key=="2026-12-21"{initial().repos.into_iter().map(|r|r.name).collect::<Vec<_>>()}else{vec![]};
 e.repos.retain(|r|useful(r)||seed_names.iter().any(|n|n==&r.name));
 if e.repos.len()<n {e.fetched_at.clear();}
 e
 });
 let previous=today.checked_sub_days(Days::new(1)).unwrap_or(today);
 if d!=today && d!=previous {
  return cached.unwrap_or_else(||if key=="2026-12-21"{initial()}else{Edition{date:key,fetched_at:String::new(),repos:vec![],sources:vec![],initial:false}});
 }
 if let Some(e)=&cached {let age=DateTime::parse_from_rfc3339(&e.fetched_at).map(|t|clock()-t.timestamp_millis()).unwrap_or(i64::MAX); if age<(if e.repos.is_empty(){1800000}else{10800000}) && (d==today || DateTime::parse_from_rfc3339(&e.fetched_at).is_ok_and(|t|local_day(t.timestamp_millis())==today)){return e.clone()}}
 let ((mut g,sg),(mut l,sl),(mut c,sc),r1,r2,r3)=join!(gh(d),gl(d),cb(d),release("rust-lang/rust",d),release("cloudflare/workers-rs",d),release("modelcontextprotocol/servers",d));
 g.append(&mut l);g.append(&mut c);g.extend(r1);g.extend(r2);g.extend(r3);
 if key=="2026-12-21"{let mut s=initial().repos;s.append(&mut g);g=s;}
 if g.is_empty() {if let Some(existing)=cached.clone().filter(|e|!e.repos.is_empty()){return existing}}
 dedup(&mut g);g.truncate(30);
 let e=Edition{date:key.clone(),fetched_at:iso(),repos:g,sources:vec![sg,sl,sc],initial:false};
 if let (Ok(db),Ok(body))=(env.d1("DB"),serde_json::to_string(&e)){if let Ok(s)=db.prepare("INSERT INTO editions(day,body,updated_at) VALUES(?1,?2,?3) ON CONFLICT(day) DO UPDATE SET body=excluded.body,updated_at=excluded.updated_at").bind(&[key.into(),body.into(),e.fetched_at.clone().into()]){let _=s.run().await;}}
 e
}
async fn comparison(raw:&str,e:&Edition)->Comparison{
 let input=clean(raw,270);
 let Some((f,n))=repo_ref(&input)else{return Comparison{input,base:None,notice:"Usa un enlace HTTPS directo a un repositorio público, sin parámetros ni credenciales.".into()}};
 let found=e.repos.iter().find(|r|r.host==f&&r.name.eq_ignore_ascii_case(&n)).cloned()
 .or_else(||initial().repos.into_iter().find(|r|r.host==f&&r.name.eq_ignore_ascii_case(&n)));
 if let Some(base)=found{return Comparison{input,base:Some(base),notice:"Comparación temática con datos públicos ya guardados en el radar. No se conectó ninguna cuenta.".into()};}
 let api=match f.as_str(){"GitHub"=>format!("https://api.github.com/repos/{n}"),"GitLab"=>format!("https://gitlab.com/api/v4/projects/{}",url::form_urlencoded::byte_serialize(n.as_bytes()).collect::<String>()),_=>format!("https://codeberg.org/api/v1/repos/{n}")};
 let mut base=get(&api).await.and_then(|v|map_repo(&v,&f,&e.date)).filter(|r|r.name.eq_ignore_ascii_case(&n));
 if base.is_none()&&f=="GitHub" {
  let n_encoded=url::form_urlencoded::byte_serialize(format!("repo:{n}").as_bytes()).collect::<String>();
  if let Some(v)=get(&format!("https://api.github.com/search/repositories?q={n_encoded}&per_page=5")).await{
   base=v["items"].as_array().into_iter().flatten().filter_map(|v|map_repo(v,&f,&e.date)).find(|r|r.name.eq_ignore_ascii_case(&n));
  }
 }
 let core= f=="GitHub" && n.eq_ignore_ascii_case("eddyflores100-lang/alicelabs-core");
 if base.is_none()&&core{
  base=Some(Repo{name:"eddyflores100-lang/alicelabs-core".into(),host:"GitHub".into(),url:"https://github.com/eddyflores100-lang/alicelabs-core".into(),published:"2026-11-12".into(),kind:"reference".into(),description:"IDE de IA multiproyecto para web y Android con revisión de cambios y aprobación de herramientas.".into(),license:Some("MIT".into()),stars:0,features:vec!["Agentes".into(),"Desarrollo".into(),"Gobernanza".into()],evidence:"Metadatos y licencia verificados el 21 de diciembre de 2026; referencia conservada cuando no responde la API.".into(),practical:String::new(),reviewed:true});
 }
 let notice=if base.is_some(){if core{"Comparación temática a partir de los metadatos públicos de AliceLabs Core. No se conectó ninguna cuenta."}else{"Comparación temática basada en las descripciones y etiquetas públicas. No se conectó ninguna cuenta."}}else{"No pude comprobar los datos públicos de ese repo. Puede ser privado, no existir o estar temporalmente limitado."}.into();
 Comparison{input,base,notice}
}
fn saved(req:&Request)->Vec<String>{
 req.headers().get("cookie").ok().flatten().and_then(|s|s.split(';').find_map(|p|p.trim().strip_prefix("rp_watch=").map(str::to_owned))).unwrap_or_default().split('|').take(20).filter(|s|valid_watch(s)).map(str::to_owned).collect()
}
fn valid_watch(s:&str)->bool{s.len()<=125&&["GitHub:","GitLab:","Codeberg:"].iter().any(|p|s.starts_with(p))&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b":/_.-".contains(&b))}
#[event(fetch)]
async fn fetch(mut req:Request,env:Env,_ctx:Context)->Result<Response>{
 let u=req.url()?;let p=u.path();let today=local_day(clock());
 if p=="/style.css"{return txt(include_str!("style.css").into(),"text/css; charset=utf-8")}
 if p=="/healthz"{return txt("{\"ok\":true,\"runtime\":\"rust\"}".into(),"application/json")}
 if p=="/robots.txt"{return txt("User-agent: *\nDisallow: /seguimiento\n".into(),"text/plain")}
 if p=="/seguimiento"&&req.method()==Method::Post{
  let origin=req.headers().get("origin")?.unwrap_or_default(); if origin!=u.origin().ascii_serialization(){return Response::error("Origen no permitido",403)}
  let mut w=saved(&req);let form=req.form_data().await?;let rid=match form.get("id"){Some(FormEntry::Field(s)) if valid_watch(&s)=>s,_=>return Response::error("Identificador no válido",400)};
  if let Some(idx)=w.iter().position(|x|x==&rid){w.remove(idx);}else{w.truncate(19);w.push(rid);}
  let d=match form.get("dia"){Some(FormEntry::Field(s))=>NaiveDate::parse_from_str(&s,"%Y-%m-%d").unwrap_or(today),_=>today};
  let mut out=Response::empty()?.with_status(303);
 out.headers_mut().set("location",&format!("/?dia={d}#edicion"))?;
  out.headers_mut().set("set-cookie",&format!("rp_watch={}; Path=/; Max-Age=31536000; HttpOnly; Secure; SameSite=Lax",w.join("|")))?;
  return Ok(out)
 }
 if req.method()!=Method::Get{return Response::error("Método no permitido",405)}
 if !matches!(p,"/"|"/feed.xml"|"/api/edition"){return Response::error("No encontrado",404)}
 let pick=|k:&str|u.query_pairs().find(|(a,_)|a==k).map(|(_,v)|v.into_owned()).unwrap_or_default();
 let d=NaiveDate::parse_from_str(&pick("dia"),"%Y-%m-%d").ok().filter(|d|*d<=today).unwrap_or(today);
 let raw=pick("repo");
 let (e,h)=join!(edition(&env,d,today),history(&env));
 if p=="/feed.xml"{return txt(view::rss(&e,&u.origin().ascii_serialization()),"application/rss+xml; charset=utf-8")}
 if p=="/api/edition"{return txt(serde_json::to_string(&e).unwrap_or_default(),"application/json; charset=utf-8")}
 let f=Filters{query:clean(&pick("q"),80),tag:clean(&pick("tema"),35),host:clean(&pick("host"),20),kind:clean(&pick("tipo"),10),saved:pick("guardados")=="1",watch:saved(&req),min:pick("min").parse::<u8>().unwrap_or(0).min(10)};
 let c=if raw.is_empty(){None}else{Some(comparison(&raw,&e).await)};
 txt(view::page(&e,&h,f,c),"text/html; charset=utf-8")
}
#[event(scheduled)]
async fn scheduled(_event:ScheduledEvent, env:Env,_ctx:ScheduleContext){
 let d=local_day(clock());let prior=d.checked_sub_days(Days::new(1)).unwrap_or(d);let _=join!(edition(&env,d,d),edition(&env,prior,d));
}
