const panel=document.querySelector('[data-community]');
if(panel){
 const endpoint='https://repopulso-community.eddyflores100.workers.dev/v1/community';
 const by=id=>document.getElementById('community-'+id);
 const picker=by('project'),form=by('form'),fields=form.querySelector('fieldset');
 const flag=by('status'),counts=by('counts'),list=by('reviews');
 const localKey='repopulso.community.browser-key.v1';
 let sequence=0;
 const key=()=>{
   try{
     let value=localStorage.getItem(localKey);
     if(!/^[a-f0-9]{48}$/.test(value||'')){
       value=[...crypto.getRandomValues(new Uint8Array(24))].map(x=>x.toString(16).padStart(2,'0')).join('');
       localStorage.setItem(localKey,value);
     }
     return value;
   }catch{return null;}
 };
 const active=()=>picker?picker.value:panel.dataset.community;
 const labels={positive:'Useful',mixed:'Mixed',negative:'Not useful'};
 const contexts={evaluated:'Evaluated',personal:'Personal project',team:'Team use'};
 const result=async(options={},repo=active())=>{
   const url=new URL(endpoint);if(!options.method)url.searchParams.set('repo',repo);
   const req=await fetch(url,{...options,credentials:'omit',cache:'no-store',referrerPolicy:'no-referrer'});
   const response=await req.json();if(!req.ok||response.repo!==repo)throw Error(typeof response.error==='string'?response.error:'Community feedback is temporarily unavailable.');
   return response;
 };
 function draw(v){
   counts.hidden=false;
   for(const id of Object.keys(labels))by(id).textContent=Number.isSafeInteger(v.counts?.[id])?String(v.counts[id]):'—';
   list.replaceChildren();
   const rows=Array.isArray(v.reviews)?v.reviews:[];
   if(!rows.length){const p=document.createElement('p');p.textContent='No approved written reviews yet.';list.append(p);return;}
   for(const r of rows){
     const article=document.createElement('article');article.className='rp-community-review';
     const title=document.createElement('h4');title.textContent=[labels[r.verdict]||'Review',contexts[r.usage],r.updated].filter(Boolean).join(' · ');
     const add=(label,text)=>{const p=document.createElement('p');const strong=document.createElement('strong');strong.textContent=label+' ';p.append(strong,String(text||''));article.append(p);};
     article.append(title);add('What worked:',r.works);add('Needs improvement:',r.fails);
     if(/^[a-f0-9-]{36}$/.test(r.id||'')){const a=document.createElement('a');a.textContent='Report this review';a.href='mailto:contacto@alicelabs.site?'+new URLSearchParams({subject:'RepoPulso community report '+r.id,body:'Repository: '+v.repo+'\nPlease explain your concern: '});article.append(a);}
     list.append(article);
   }
 }
 async function load(){
   const id=++sequence,repo=active();
   fields.disabled=true;counts.hidden=true;list.replaceChildren();form.reset();
   if(!repo){flag.textContent='Choose a repository to read community feedback.';return;}
   flag.textContent='Loading community feedback…';
   try{const v=await result({},repo);if(id!==sequence)return;draw(v);
     try{void localStorage.length;fields.disabled=false;}catch{fields.disabled=true;}
     flag.textContent=fields.disabled?'Feedback is readable; enable local browser storage to vote.':'Community votes reflect self-reported use, not verified purchases.';
   }catch(e){if(id===sequence)flag.textContent=e.message;}
 }
 async function save(action){
   const repo=active(),browser=key(),id=sequence;
   if(!repo||fields.disabled)return;
   if(!browser){flag.textContent='Enable local browser storage to vote.';return;}
   const data={action,repo,key:browser};
   if(action!=='remove'){data.verdict=by('verdict').value;data.firsthand=by('firsthand').checked;}
   if(action==='review'){data.usage=by('usage').value;data.works=by('works').value.trim();data.fails=by('fails').value.trim();}
   fields.disabled=true;flag.textContent='Saving…';
   try{
     const res=await result({method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(data)},repo);
     if(id!==sequence)return;
     draw(res);
     flag.textContent=action==='remove'?'Your vote and review were withdrawn.':res.queued?'Vote saved. Your written review is pending moderation.':'Vote saved.';
     if(action==='remove'||action==='review') form.reset();
   }catch(e){if(id===sequence)flag.textContent=e.message;}
   finally{if(id===sequence)fields.disabled=false;}
 }
 form.addEventListener('submit',event=>{event.preventDefault();save(event.submitter?.value==='review'?'review':'vote');});
 by('remove').addEventListener('click',()=>save('remove'));
 if(picker)picker.addEventListener('change',load);
 load();
}
