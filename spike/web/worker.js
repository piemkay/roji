// PROTOTYPE worker: owns the core and the OPFS database; does the network for sync.
import init, { Core } from './pkg/device_web.js';
const qs = new URLSearchParams(location.search);
const skew = +(qs.get('skew') || 0);           // simulated device clock skew, ms
const now = () => Date.now() + skew;
let core = null; const subs = [];
const post = (m) => postMessage(m);
const t0 = performance.now();

async function openCore() {
  if (qs.get('breakopfs')) { delete StorageManager.prototype.getDirectory; }
  await init();
  const wasmMs = Math.round(performance.now() - t0);
  const fresh = Math.floor(Math.random() * 2 ** 40);
  // One owner at a time: wait for the Web Lock, so a second tab queues instead of failing.
  const lockName = 'roji-db';
  const held = await navigator.locks.query();
  if (held.held?.some((l) => l.name === lockName)) post({ status: { waiting: true } });
  await new Promise((gotLock) => navigator.locks.request(lockName, () => new Promise(async (release) => {
    try { core = await Core.open(fresh); }
    catch (e) { post({ status: { error: String(e.message || e) } }); release(); return; }
    post({ status: { waiting: false, owner: true, node: core.node(), wasmInitMs: wasmMs, openMs: Math.round(performance.now() - t0) } });
    gotLock();
    // Keep the lock for the life of the worker.
  })));
  publish();
  syncLoop();
}

function publish() { if (!core) return; for (const q of subs) post({ view: JSON.parse(core.query(JSON.stringify(q))) }); }

let syncing = false;
async function syncOnce() {
  if (!core || syncing || qs.get('offline')) return;
  syncing = true;
  try {
    const out = JSON.parse(core.outbox());
    if (out.ops.length) {
      const r = await fetch('/sync/push', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(out) });
      if (r.ok) core.mark_sent(JSON.stringify(await r.json()));
    }
    const r = await fetch('/sync/pull?after=' + core.cursor());
    if (r.ok && core.receive(await r.text(), now())) publish();
    post({ status: { online: true, lastSync: new Date().toISOString(), unsent: JSON.parse(core.outbox()).ops.length } });
  } catch (e) { post({ status: { online: false, unsent: JSON.parse(core.outbox()).ops.length } }); }
  finally { syncing = false; }
}
function syncLoop() { syncOnce(); setInterval(syncOnce, +(qs.get('every') || 2000)); }

const fns = {
  dispatch(msg) { core.dispatch(JSON.stringify(msg), now()); publish(); syncOnce(); },
  query(q) { return JSON.parse(core.query(JSON.stringify(q))); },
  subscribe(q) { subs.push(q); publish(); },
  sync() { return syncOnce(); },
  // test hook: write n captures in a loop without yielding
  burst(n, prefix) { for (let i = 0; i < n; i++) core.dispatch(JSON.stringify({ type: 'Capture', content: { type: 'Capture', content: { id: prefix + i, title: prefix + ' ' + i } } }), now()); publish(); },
};
self.onmessage = async ({ data: { id, fn, args } }) => {
  try {
    if (!core && fn !== 'subscribe') throw new Error('not open');
    postMessage({ id, result: await fns[fn](...args) });
  } catch (e) { postMessage({ id, error: String(e.message || e) }); }
};
openCore();
