// Durable Object persistence and HTTP transport; submission validation lives in Rust/Wasm.
import { DurableObject } from 'cloudflare:workers';
import validator from './communitywire.wasm';
import bootstrap from './catalog.txt';
const PAGE='https://alicelabs-llc.github.io';
const FEED=PAGE+'/repopulso/data/discovery.json';
const SEED=new Set(JSON.parse(bootstrap));
const enc=new TextEncoder(),dec=new TextDecoder();
const VERDICTS=['positive','mixed','negative'];
let rust, catalog={until:0,keys:SEED};
const json=(v,status=200,headers={})=>new Response(JSON.stringify(v),{status,headers:{'Content-Type':'application/json; charset=utf-8','Cache-Control':'no-store','X-Content-Type-Options':'nosniff',...headers}});
const fromRepo=r=>{
 try {
  const u=new URL(r?.repo?.url);
  const h={'github.com':'github','gitlab.com':'gitlab','codeberg.org':'codeberg'}[u.hostname];
  if(!h||u.protocol!=='https:'||u.username||u.password||u.port||u.search||u.hash)return null;
  return h+u.pathname.toLowerCase().replace(/\/$/,'');
 }catch{return null;}
};
async function allowed(repo){
  const now=Date.now();
  if(catalog.until<now){
    try{
      const r=await fetch(FEED,{headers:{Accept:'application/json'},cf:{cacheEverything:true,cacheTtl:180}});
      const data=r.ok?await r.json():null;
      if(Array.isArray(data?.repositories)){
        catalog={until:now+180000,keys:new Set([...SEED,...data.repositories.map(fromRepo).filter(Boolean)])};
      }else catalog.until=now+30000;
    }catch{catalog.until=now+30000;}
  }
  return catalog.keys.has(repo);
}
async function limitedBody(r){
 const n=Number(r.headers.get('Content-Length')||0);if(n>8192||!r.body)return null;
 const reader=r.body.getReader();const buf=new Uint8Array(8192);let i=0;
 try{for(;;){const {value,done}=await reader.read();if(done)break;if(i+value.length>buf.length){await reader.cancel();return null}buf.set(value,i);i+=value.length;}}
 finally{reader.releaseLock();}
 return i?buf.subarray(0,i):null;
}
function check(bytes){
 rust??=new WebAssembly.Instance(validator,{}).exports;
 const a=rust.voice_input(bytes.length);if(!a)return {error:'Request too large.'};
 new Uint8Array(rust.memory.buffer,a,bytes.length).set(bytes);
 const b=rust.voice_validate();return JSON.parse(dec.decode(new Uint8Array(rust.memory.buffer,b,rust.voice_len())));
}
const hex=b=>Array.from(new Uint8Array(b),k=>k.toString(16).padStart(2,'0')).join('');
async function sign(secret,data){
 const key=await crypto.subtle.importKey('raw',enc.encode(secret),{name:'HMAC',hash:'SHA-256'},false,['sign']);
 return hex(await crypto.subtle.sign('HMAC',key,enc.encode(data)));
}

export class CommunityLedger extends DurableObject{
 constructor(ctx,env){
  super(ctx,env);this.storage=ctx.storage;this.sql=ctx.storage.sql;
  this.sql.exec(`CREATE TABLE IF NOT EXISTS reviews(
    id TEXT PRIMARY KEY, repo TEXT NOT NULL, actor TEXT NOT NULL,
    verdict TEXT NOT NULL CHECK(verdict IN ('positive','mixed','negative')),
    works TEXT, fails TEXT, usage TEXT, moderation TEXT NOT NULL CHECK(moderation IN ('none','pending','approved','rejected')),
    updated INTEGER NOT NULL, UNIQUE(repo,actor));
    CREATE INDEX IF NOT EXISTS reviews_public ON reviews(repo,moderation,updated);
    CREATE TABLE IF NOT EXISTS rate_windows(digest TEXT PRIMARY KEY,count INTEGER NOT NULL,expires INTEGER NOT NULL);
    CREATE INDEX IF NOT EXISTS rate_expiry ON rate_windows(expires);`);
 }
 summary(repo){
  const counts={positive:0,mixed:0,negative:0};
  for(const x of this.sql.exec('SELECT verdict,COUNT(*) AS vote_count FROM reviews WHERE repo=? GROUP BY verdict',repo))if(VERDICTS.includes(x.verdict))counts[x.verdict]=x.vote_count;
  const reviews=this.sql.exec("SELECT id,verdict,works,fails,usage,updated FROM reviews WHERE repo=? AND moderation='approved' ORDER BY updated DESC LIMIT 20",repo).toArray().map(x=>({...x,updated:new Date(x.updated).toISOString().slice(0,10)}));
  return {repo,counts,reviews};
 }
 async fetch(request){
  const {action,repo,actor,digest,verdict,works,fails,usage}=await request.json();
  if(action==='summary')return json(this.summary(repo));
  const now=Date.now();
  const info=this.storage.transactionSync(()=>{
    this.sql.exec('DELETE FROM rate_windows WHERE expires<?',now);
    const count=this.sql.exec('INSERT INTO rate_windows(digest,count,expires) VALUES(?,1,?) ON CONFLICT(digest) DO UPDATE SET count=count+1 WHERE count<16 RETURNING count',digest,now+900000).toArray();
    if(!count.length)return {status:429,error:'Too many submissions from this network. Try again later.'};
    if(action==='remove'){
      this.sql.exec('DELETE FROM reviews WHERE repo=? AND actor=?',repo,actor);
      return {status:200};
    }
    const writer=action==='review';
    this.sql.exec(`INSERT INTO reviews(id,repo,actor,verdict,works,fails,usage,moderation,updated)
      VALUES(?,?,?,?,?,?,?,?,?) ON CONFLICT(repo,actor) DO UPDATE SET verdict=excluded.verdict,
      works=COALESCE(excluded.works,reviews.works),fails=COALESCE(excluded.fails,reviews.fails),usage=COALESCE(excluded.usage,reviews.usage),
      moderation=CASE WHEN excluded.moderation='pending' OR (reviews.moderation='approved' AND reviews.verdict<>excluded.verdict)
      THEN 'pending' ELSE reviews.moderation END,updated=excluded.updated`,
      crypto.randomUUID(),repo,actor,verdict,works??null,fails??null,usage??null,writer?'pending':'none',now);
    return {status:200,queued:writer};
  });
  if(info.error)return json({error:info.error},info.status);
  return json({...this.summary(repo),action,queued:info.queued||false});
 }
}

export default {async fetch(request,env){
  const url=new URL(request.url);const origin=request.headers.get('Origin');
  const cors=origin===PAGE?{'Access-Control-Allow-Origin':PAGE,'Vary':'Origin'}:{};
  if(url.pathname!=='/v1/community')return json({error:'Not found.'},404,cors);
  if(origin&&origin!==PAGE)return json({error:'Origin is not supported.'},403,cors);
  if(request.method==='OPTIONS'&&origin===PAGE)return new Response(null,{status:204,headers:{...cors,'Access-Control-Allow-Methods':'GET, POST, OPTIONS','Access-Control-Allow-Headers':'Content-Type','Access-Control-Max-Age':'600'}});
  try {
    let data;
    if(request.method==='GET'){
      const repo=url.searchParams.get('repo')||'';
      if(repo.length>220||!await allowed(repo))return json({error:'Repository not available in the community catalog.'},404,cors);
      data={action:'summary',repo};
    }else if(request.method==='POST'){
      if(origin!==PAGE)return json({error:'Open the RepoPulso Community page to submit.'},403);
      if(request.headers.get('Content-Type')?.split(';')[0].trim()!=='application/json')return json({error:'Use application/json.'},415,cors);
      if(!env.ABUSE_KEY)return json({error:'Voting is temporarily unavailable.'},503,cors);
      const body=await limitedBody(request);if(!body)return json({error:'Invalid or oversized submission.'},400,cors);
      const signed=check(body);if(signed.error)return json({error:signed.error},422,cors);
      if(!await allowed(signed.repo)&&signed.action!=='remove')return json({error:'Repository not available in the community catalog.'},404,cors);
      const actor=hex(await crypto.subtle.digest('SHA-256',enc.encode(signed.repo+'\n'+signed.key)));
      const net=request.headers.get('CF-Connecting-IP')??'unavailable';
      const digest=await sign(env.ABUSE_KEY,Math.floor(Date.now()/900000)+'\n'+net);
      const {key,...fields}=signed;
      data={...fields,actor,digest};
    }else return json({error:'Method not allowed.'},405,{...cors,Allow:'GET, POST, OPTIONS'});
    const object=env.COMMUNITY.getByName('public-catalog-v1');
    const response=await object.fetch('https://community.internal/entry',{method:'POST',body:JSON.stringify(data)});
    return new Response(response.body,{status:response.status,headers:{'Content-Type':'application/json; charset=utf-8','Cache-Control':'no-store','X-Content-Type-Options':'nosniff',...cors}});
  }catch{return json({error:'Community feedback is temporarily unavailable.'},503,cors);}
}};
