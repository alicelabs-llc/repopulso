// HTTP transport adapter; JSON-RPC, MCP tools and repository queries run in Rust/Wasm.
import module from './repomcp.wasm';
import fallback from './fallback.txt';
const HOME='https://alicelabs-llc.github.io/repopulso';
const ORIGIN=new URL(HOME).origin;
const FEED=HOME+'/data/discovery.json';
const VERSIONS=['2025-11-25','2025-06-18','2025-03-26'];
const MAX_REQUEST=16384, MAX_SNAPSHOT=1500000;
const encoder=new TextEncoder();
let rust;
const response=(body,status=200,h={})=>new Response(body,{status,headers:{'Cache-Control':'no-store','X-Content-Type-Options':'nosniff',...h}});
const json=(body,status=200,h={})=>response(JSON.stringify(body),status,{'Content-Type':'application/json; charset=utf-8',...h});
async function readBounded(res,max){
 const stated=res.headers.get('Content-Length');
 if(stated && Number(stated)>max)return null;
 if(!res.body)return new Uint8Array();
 const reader=res.body.getReader();const chunks=[];let n=0;
 try {
  for(;;){const {value,done}=await reader.read();if(done)break;n+=value.length;if(n>max){await reader.cancel();return null}chunks.push(value);}
 }finally{reader.releaseLock();}
 const data=new Uint8Array(n);let at=0;for(const chunk of chunks){data.set(chunk,at);at+=chunk.length;}return data;
}
async function snapshot(){
 try {
  const r=await fetch(FEED,{redirect:'follow',headers:{Accept:'application/json'},cf:{cacheEverything:true,cacheTtlByStatus:{'200-299':120,'400-599':0}}});
  if(r.ok&&new URL(r.url).origin===ORIGIN){const bytes=await readBounded(r,MAX_SNAPSHOT);if(bytes){const data=JSON.parse(new TextDecoder().decode(bytes));if(Array.isArray(data?.repositories)&&typeof data.refreshed_at==='string')return bytes;}}
 }catch{}
 return encoder.encode(fallback);
}
function sendRust(req,feed){
 rust??=new WebAssembly.Instance(module,{}).exports;
 const addr=rust.mcp_input(req.length+feed.length);
 if(!addr)throw Error('MCP request exceeds limits');
 const input=new Uint8Array(rust.memory.buffer,addr,req.length+feed.length);
 input.set(req);input.set(feed,req.length);
 const ptr=rust.mcp_process(req.length);
 const n=rust.mcp_len();
 return n?new Uint8Array(rust.memory.buffer,ptr,n).slice():null;
}
export default {async fetch(req){
 const url=new URL(req.url);
 const origin=req.headers.get('Origin');
 const allow=origin===ORIGIN?{'Access-Control-Allow-Origin':ORIGIN,'Vary':'Origin'}:{};
 if(url.pathname==='/'||url.pathname==='/.well-known/mcp.json'){
   if(req.method!=='GET'&&req.method!=='HEAD')return response('Method not allowed',405,{Allow:'GET, HEAD'});
   if(req.method==='HEAD')return response(null,200,{'Content-Type':'application/json; charset=utf-8'});
   return json({name:'RepoPulso',endpoint:url.origin+'/mcp',transport:'streamable-http',protocol_versions:VERSIONS,
      auth:'none',scope:'read-only',project:HOME+'/',guide:HOME+'/agents/'});
 }
 if(url.pathname!=='/mcp')return response('Not found',404);
 if(origin!==null&&origin!==ORIGIN)return response('Origin not allowed',403);
 if(req.method==='OPTIONS')return response(null,204,{...allow,'Access-Control-Allow-Methods':'POST, OPTIONS','Access-Control-Allow-Headers':'Content-Type, Accept, MCP-Protocol-Version'});
 if(req.method!=='POST')return response('Use POST for this stateless MCP endpoint.',405,{Allow:'POST, OPTIONS',...allow});
 const version=req.headers.get('MCP-Protocol-Version');
 if(version&&!VERSIONS.includes(version))return json({error:'Unsupported MCP protocol version'},400,allow);
 if(req.headers.get('Content-Type')?.split(';')[0].trim().toLowerCase()!=='application/json')return json({error:'Use application/json'},415,allow);
 const accept=req.headers.get('Accept')||'*/*';
 if(!/(application\/json|application\/\*|\*\/\*)/i.test(accept))return json({error:'Accept application/json'},406,allow);
 const bytes=await readBounded(req,MAX_REQUEST);
 if(!bytes)return json({error:'Request too large'},413,allow);
 let needsData=false;try{const message=JSON.parse(new TextDecoder().decode(bytes));needsData=message?.jsonrpc==='2.0'&&message.method==='tools/call'&&message.id!=null;}catch{}
 const feed=needsData?await snapshot():encoder.encode('null');
 const result=sendRust(bytes,feed);
 return result?response(result,200,{'Content-Type':'application/json; charset=utf-8',...allow}):response(null,202,allow);
}};
