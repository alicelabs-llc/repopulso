// DOM adapter only. Matching, filtering and sort comparison execute in Rust/Wasm.
const input = document.querySelector('#desk-query');
if (input) {
  const form = document.querySelector('#desk-filters');
  const grid = document.querySelector('.unified-results');
  const rows = [...grid.querySelectorAll('[data-marks]')];
  const counter = document.querySelector('#desk-count');
  const tools = document.querySelector('#desk-tools');
  const savedOnly = document.querySelector('#desk-saved');
  const feedback = document.querySelector('#desk-feedback');
  const comparePanel = document.querySelector('#desk-compare');
  const shared = document.querySelector('#desk-shared');
  const filterHint = document.querySelector('#desk-hint');
  const signal = document.querySelector('#desk-signal');
  const license = document.querySelector('#desk-license');
  const order = document.querySelector('#desk-order');
  const noResults = document.querySelector('#desk-empty');
  const pager = document.querySelector('.rp-pagination');
  const prev = document.querySelector('#desk-prev');
  const next = document.querySelector('#desk-next');
  const pageLabel = document.querySelector('#desk-page');
  const pageSize = 12;
  let page = 1;
  try {
    const response = await fetch(new URL('./search.wasm', import.meta.url));
    if (!response.ok) throw new Error('Search unavailable');
    const {instance} = await WebAssembly.instantiate(await response.arrayBuffer());
    const wasm = instance.exports;
    const encoder = new TextEncoder();
    const pointer = wasm.search_buffer();
    const items = rows.map((node, i) => ({node, i, bytes: encoder.encode(node.dataset.index)}));
    const key='repopulso.saved.v1';
    let saved=new Set();
    try {const entries=JSON.parse(localStorage.getItem(key)||'[]');if(Array.isArray(entries)) saved=new Set(entries.filter(x=>typeof x==='string').slice(0,100));} catch {}
    const selectedRows=new Map();
    const params=new URLSearchParams(location.search);
    const trustedRepo=(raw)=>{
      try {const u=new URL(raw);if(!['github.com','gitlab.com','codeberg.org'].includes(u.hostname)||u.protocol!=='https:'||u.username||u.password||u.port||u.search||u.hash)return null;
      const parts=u.pathname.split('/').filter(Boolean);if(parts.length<2||parts.length>(u.hostname==='gitlab.com'?6:2)||parts.some(x=>!/^[a-zA-Z0-9_.-]{1,75}$/.test(x) || x==="." || x===".."))return null;
      return u.origin+'/'+parts.join('/');}catch{return null}
    };
    const savedView=params.get('view')==='saved';
    const compareView=params.get('view')==='compare';
    if(savedView){
      document.body.classList.add('rp-saved-mode');
      savedOnly.checked=true;
      document.querySelector('#workspace-title').textContent='Saved repositories';
      document.querySelector('#workspace-intro').textContent='Your personal shortlist in this browser. No account or sync.';
      document.querySelector('#workspace-results').textContent='Your shortlist';
      document.querySelector('#workspace-metrics').hidden=true;
      const feature=document.querySelector('#workspace-feature');if(feature)feature.hidden=true;
      document.querySelector('[data-rp-current]').textContent='Saved Repositories';
      for(const a of document.querySelectorAll('[data-workspace="overview"]'))a.removeAttribute('aria-current');
      for(const a of document.querySelectorAll('[data-workspace="saved"]'))a.setAttribute('aria-current','page');
    }
    if(compareView){
      document.querySelector('#workspace-title').textContent='Compare repositories';
      document.querySelector('#workspace-intro').textContent='Select two repositories below to compare their public snapshot.';
      document.querySelector('#workspace-results').textContent='Choose repositories';
      document.querySelector('#workspace-metrics').hidden=true;
      const feature=document.querySelector('#workspace-feature');if(feature)feature.hidden=true;
      document.querySelector('[data-rp-current]').textContent='Compare Repositories';
      for(const a of document.querySelectorAll('[data-workspace="overview"]'))a.removeAttribute('aria-current');
      for(const a of document.querySelectorAll('[data-workspace="compare"]'))a.setAttribute('aria-current','page');
      const a=document.createElement('a');a.href='compare/';a.textContent='Read the comparison guide ↗';
      shared.append(a);
      for(const key of ['a','b']){
        const url=trustedRepo(params.get(key)||'');
        if(!url)continue;
        const item=items.find(x=>x.node.dataset.url.toLowerCase()===url.toLowerCase());
        if(item) selectedRows.set(item.node.dataset.url,item);
        else {
          const p=document.createElement('p');p.className='flag';
          const out=document.createElement('a');out.href=url;out.textContent='Open original repository ↗';
          p.append('A shared repository is outside the latest snapshot. ',out);shared.append(p);
        }
      }
    }
    const missing=document.createElement('div');
    missing.className='rp-saved-archive';
    shared.after(missing);
    const target=trustedRepo(params.get('repo')||'');
    if (params.has('q')) input.value=params.get('q').slice(0,120);
    const selectFromUrl=(select,k)=>{const value=params.get(k);if(value&&Array.from(select.options).some(option=>option.value===value))select.value=value;};
    selectFromUrl(signal,'signal');selectFromUrl(license,'license');selectFromUrl(order,'sort');
    if(target){
      const item=items.find(x=>x.node.dataset.url.toLowerCase()===target.toLowerCase());
      if(item){input.value=item.node.dataset.name;item.node.querySelector('details').open=true;item.node.classList.add('flash-row');}
      else{
       const p=document.createElement('p');p.className='flag';p.append('This repository is not in the current sample. ');
       const a=document.createElement('a');a.href=target;a.textContent='Open the original repository ↗';p.append(a);shared.append(p);
      }
    }
    const copy=async (url,label)=>{try{await navigator.clipboard.writeText(url);feedback.textContent=label+' copied.';}catch{feedback.textContent=url;}};
    const viewLink=()=>{const u=new URL(location.pathname,location.origin);if(compareView)u.searchParams.set('view','compare');if(input.value.trim())u.searchParams.set('q',input.value.trim());if(signal.value!=='0')u.searchParams.set('signal',signal.value);if(license.value!=='0')u.searchParams.set('license',license.value);if(order.value!=='editorial')u.searchParams.set('sort',order.value);return u.href;};
    const drawCompare=()=>{
      comparePanel.replaceChildren();comparePanel.hidden=selectedRows.size===0;
      if(comparePanel.hidden)return;
      const h=document.createElement('h2');h.textContent=selectedRows.size===1?'Choose one more repository':'Selected repositories';comparePanel.append(h);
      const ul=document.createElement('ul');
      for(const item of selectedRows.values()){
        const n=item.node;const li=document.createElement('li');const a=document.createElement('a');a.href=n.dataset.url;a.textContent=n.dataset.name;
        const format=(value)=>String(value)==='-2147483648'?'—':Number(value).toLocaleString('en-US',{signDisplay:'exceptZero'});
        li.append(a,' · '+Number(n.dataset.star).toLocaleString('en-US')+' lifetime stars · '+n.dataset.lic+
          ' · ~24h '+format(n.dataset.day)+' · ~7d '+format(n.dataset.week));ul.append(li);
      }
      comparePanel.append(ul);
      if(selectedRows.size===2){
        const u=new URL(location.pathname,location.origin);const names=[...selectedRows.keys()];
        u.searchParams.set('view','compare');u.searchParams.set('a',names[0]);u.searchParams.set('b',names[1]);
        const share=document.createElement('a');share.href=u.href;share.textContent='Share this comparison';
        share.addEventListener('click',e=>{if(!navigator.clipboard||e.ctrlKey||e.metaKey||e.shiftKey||e.altKey)return;e.preventDefault();copy(share.href,'Comparison link');});
        comparePanel.append(share);
      }
      const info=document.createElement('p');
      info.textContent='These are public snapshot signals, not a code, safety or license-compatibility review.';comparePanel.append(info);
    };

    const run = () => {
      const q = encoder.encode(input.value);
      const matches = [];
      const ordering = order.value;
      const selected = Number(signal.value);
      const only = Number(license.value);
      if (ordering === 'editorial') items.sort((a, b) => wasm.search_cmp(b.i, a.i));
      else items.sort((a, b) => wasm.search_cmp(Number(a.node.dataset[ordering]), Number(b.node.dataset[ordering])) || wasm.search_cmp(b.i, a.i));
      for (const {node, bytes} of items) {
        let matched = false;
        const buffer = new Uint8Array(wasm.memory.buffer, pointer, 4096);
        if (q.length + bytes.length <= buffer.length) {
          buffer.set(q, 0); buffer.set(bytes, q.length);
          matched = wasm.search_accept(q.length, bytes.length, selected, Number(node.dataset.marks), Number(node.dataset.license), only) === 1;
        }
        if(savedOnly.checked&&!saved.has(node.dataset.url)) matched=false;
        if (matched) matches.push(node);
      }
      const count=matches.length;
      const pages=Math.max(1,Math.ceil(count/pageSize));
      page=Math.min(page,pages);
      const visible=new Set(matches.slice((page-1)*pageSize,page*pageSize));
      for (const {node} of items) { node.hidden=!visible.has(node);grid.append(node); }
      counter.textContent=count ? `Showing ${(page-1)*pageSize+1}–${Math.min(page*pageSize,count)} of ${count} matching · ${items.length} sampled` : `0 matching · ${items.length} sampled`;
      noResults.textContent=savedOnly.checked&&saved.size===0?'Nothing saved yet. Open Overview and choose Save on a repository.':'No repositories in this snapshot match the current filters.';
      noResults.hidden=count>0;
      pager.hidden=pages<2;
      prev.disabled=page<=1;next.disabled=page>=pages;
      pageLabel.textContent=`Page ${page} of ${pages}`;
      missing.replaceChildren();
      if(savedOnly.checked){
        const known=new Set(items.map(x=>x.node.dataset.url));
        const absent=[...saved].filter(x=>!known.has(x)&&trustedRepo(x));
        if(absent.length){
          const details=document.createElement('details');details.className='rp-about';
          const name=document.createElement('summary');name.textContent=`Saved outside this snapshot (${absent.length})`;details.append(name);
          const ul=document.createElement('ul');details.append(ul);
          for(const raw of absent){
            const li=document.createElement('li');const a=document.createElement('a');const url=trustedRepo(raw);
            a.href=url;a.textContent=new URL(url).pathname.slice(1);li.append(a,' ');
            const b=document.createElement('button');b.type='button';b.textContent='Remove';
            b.addEventListener('click',()=>{saved.delete(raw);try{localStorage.setItem(key,JSON.stringify([...saved]));}catch{}run();});
            li.append(b);ul.append(li);
          }
          missing.append(details);
        }
      }
    };
    for(const item of items){
      const n=item.node;
      const star=n.querySelector('.save-repo');const cp=n.querySelector('.compare-repo');const share=n.querySelector('.share-repo');
      if(!trustedRepo(n.dataset.url))continue;
      star.hidden=false;cp.hidden=false;
      const reflect=()=>{star.textContent=saved.has(n.dataset.url)?'Saved':'Save';star.setAttribute('aria-pressed',String(saved.has(n.dataset.url)));cp.setAttribute('aria-pressed',String(selectedRows.has(n.dataset.url)));};
      share.addEventListener('click',e=>{if(!navigator.clipboard||e.ctrlKey||e.metaKey||e.shiftKey||e.altKey)return;e.preventDefault();copy(share.href,'Repository link');});
      star.addEventListener('click',()=>{if(saved.has(n.dataset.url))saved.delete(n.dataset.url);else if(saved.size<100)saved.add(n.dataset.url);else{feedback.textContent='Remove a saved repository before adding more.';return;}try{localStorage.setItem(key,JSON.stringify([...saved]));}catch{feedback.textContent='Browser storage unavailable; saved for this visit only.';}reflect();run();});
      cp.addEventListener('click',()=>{if(selectedRows.has(n.dataset.url))selectedRows.delete(n.dataset.url);else if(selectedRows.size<2)selectedRows.set(n.dataset.url,item);else{feedback.textContent='Remove a selected repository before adding another.';return;}reflect();drawCompare();if(selectedRows.size===2)comparePanel.scrollIntoView({block:'nearest'});});
      reflect();
    }
    const clear=document.createElement('button');clear.type='button';clear.textContent='Clear saved';tools.append(clear);
    clear.addEventListener('click',()=>{saved.clear();try{localStorage.removeItem(key);}catch{} for(const {node} of items){const b=node.querySelector('.save-repo');b.textContent='Save';b.setAttribute('aria-pressed','false');}feedback.textContent='Saved list cleared.';run();});
    const firstPage=()=>{page=1;run();};
    savedOnly.addEventListener('change',firstPage);
    const flip=offset=>{page+=offset;run();document.querySelector('#discover').scrollIntoView({block:'start'});};
    prev.addEventListener('click',()=>flip(-1));next.addEventListener('click',()=>flip(1));
    document.querySelector('#desk-copy-view').addEventListener('click',()=>copy(viewLink(),'View link'));
    const density=document.querySelector('#desk-density');
    density.addEventListener('click',()=>{const compact=grid.classList.toggle('compact-results');density.setAttribute('aria-pressed',String(!compact));density.textContent=compact?'Cards view':'List view';});
    tools.hidden=false;
    form.querySelector('fieldset').disabled = false;
    filterHint.hidden = true;
    form.addEventListener('input', firstPage);
    form.addEventListener('submit', event => {event.preventDefault();run();});
    form.addEventListener('reset', () => {savedOnly.checked=savedView;requestAnimationFrame(firstPage);});
    run();
    drawCompare();
  } catch {
    filterHint.textContent = 'Search is unavailable in this browser. All snapshot cards and individual feeds remain readable.';
  }
}
