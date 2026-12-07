// PROTOTYPE. The page only talks to the worker: dispatch, query, subscribe.
const qs = new URLSearchParams(location.search);
const t0 = performance.now();
const worker = new Worker('worker.js?' + qs, { type: 'module' });
let nextId = 1; const pending = new Map();
const call = (fn, ...args) => new Promise((res, rej) => { const id = nextId++; pending.set(id, { res, rej }); worker.postMessage({ id, fn, args }); });
const timings = (window.__timings = {});
const $ = (s) => document.querySelector(s);
let status = {};
function render(view) {
  const ul = $('#today'); ul.innerHTML = '';
  for (const t of view.items) {
    const li = document.createElement('li'); li.textContent = t.title; li.dataset.id = t.id;
    const b = document.createElement('button'); b.textContent = 'Done';
    b.onclick = () => call('dispatch', { type: 'Today', content: { type: 'Done', content: { id: t.id } } });
    li.append(b); ul.append(li);
  }
  window.__today = view;
  $('#state').textContent = JSON.stringify({ ...status, timings, items: view.items.length }, null, 1);
}
worker.onmessage = ({ data }) => {
  if (data.view) {
    if (!timings.firstTodayMs) { timings.firstTodayMs = Math.round(performance.now() - t0); }
    return render(data.view);
  }
  if (data.status) { status = { ...status, ...data.status }; window.__status = status;
    const b = $('#banner'); b.style.display = data.status.error || data.status.waiting ? 'block' : 'none';
    b.textContent = data.status.error ? 'Storage unavailable: ' + data.status.error : data.status.waiting ? 'Roji is open in another tab. Close it to use this one.' : '';
    $('#state').textContent = JSON.stringify({ ...status, timings }, null, 1); return; }
  const p = pending.get(data.id); pending.delete(data.id);
  data.error ? p.rej(new Error(data.error)) : p.res(data.result);
};
window.__call = call;
$('#f').onsubmit = async (e) => {
  e.preventDefault(); const title = $('#t').value; $('#t').value = '';
  const s = performance.now();
  await call('dispatch', { type: 'Capture', content: { type: 'Capture', content: { id: crypto.randomUUID(), title } } });
  timings.lastCaptureMs = +(performance.now() - s).toFixed(1);
};
call('subscribe', 'Today');
