// DOM adapter only. Matching, filtering and sort comparison execute in Rust/Wasm.
const input = document.querySelector('#desk-query');
if (input) {
  const form = document.querySelector('#desk-filters');
  const grid = document.querySelector('.unified-results');
  const rows = [...grid.querySelectorAll('[data-marks]')];
  const counter = document.querySelector('#desk-count');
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
        node.hidden = !matched;
        if (matched) count++;
        grid.append(node);
      }
      counter.textContent = `${count} of ${items.length} repositories`;
      noResults.hidden = count > 0;
    };
    form.querySelector('fieldset').disabled = false;
    filterHint.hidden = true;
    form.addEventListener('input', run);
    form.addEventListener('submit', event => {event.preventDefault();run();});
    form.addEventListener('reset', () => requestAnimationFrame(run));
    run();
  } catch {
    filterHint.textContent = 'Search is unavailable in this browser. All snapshot cards and individual feeds remain readable.';
  }
}
