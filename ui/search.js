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
    const viewLink=()=>{const u=new URL(location.pathname,location.origin);if(input.value.trim())u.searchParams.set('q',input.value.trim());if(signal.value!=='0')u.searchParams.set('signal',signal.value);if(license.value!=='0')u.searchParams.set('license',license.value);if(order.value!=='editorial')u.searchParams.set('sort',order.value);return u.href;};
    const drawCompare=()=>{
      comparePanel.replaceChildren();comparePanel.hidden=selectedRows.size===0;
      if(comparePanel.hidden)return;
      const h=document.createElement('h2');h.textContent=selectedRows.size===1?'Choose one more repository':'Selected repositories';comparePanel.append(h);
      const ul=document.createElement('ul');
      for(const item of selectedRows.values()){
        const n=item.node;const li=document.createElement('li');const a=document.createElement('a');a.href=n.dataset.url;a.textContent=n.dataset.name;
        li.append(a,' · '+Number(n.dataset.star).toLocaleString('en-US')+' lifetime stars · '+n.dataset.lic);ul.append(li);
      }
      comparePanel.append(ul);const info=document.createElement('p');
      info.textContent='These are public snapshot signals, not a code, safety or license-compatibility review.';comparePanel.append(info);
    };

    const run = () => {
      const q = encoder.encode(input.value);
      let count = 0;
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
        node.hidden = !matched;
        if (matched) count++;
        grid.append(node);
      }
      counter.textContent = `${count} of ${items.length} repositories`;
      noResults.hidden = count > 0;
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
    savedOnly.addEventListener('change',run);
    document.querySelector('#desk-copy-view').addEventListener('click',()=>copy(viewLink(),'View link'));
    const density=document.querySelector('#desk-density');
    density.addEventListener('click',()=>{const compact=grid.classList.toggle('compact-results');density.setAttribute('aria-pressed',String(!compact));density.textContent=compact?'Cards view':'List view';});
    tools.hidden=false;
    form.querySelector('fieldset').disabled = false;
    filterHint.hidden = true;
    form.addEventListener('input', run);
    form.addEventListener('submit', event => {event.preventDefault();run();});
    form.addEventListener('reset', () => {savedOnly.checked=false;requestAnimationFrame(run);});
    run();
  } catch {
    filterHint.textContent = 'Search is unavailable in this browser. All snapshot cards and individual feeds remain readable.';
  }
}
