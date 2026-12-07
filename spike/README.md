# PROTOTYPE: Spike — Capture to Today, offline, on the web

Throwaway code for [piemkay/roji#83](https://github.com/piemkay/roji/issues/83). Never merged; lives only on
`prototype/spike-capture-today`. Measured 2026-12-07 on desktop headless Chromium (Playwright); the phone
measurements are a separate ticket.

## Run it

```sh
just serve           # builds wasm, starts Postgres (docker roji-spike-pg) and the server on 127.0.0.1:8787
# from your laptop: ssh -L 8787:localhost:8787 <this box>, then open http://localhost:8787
# ?skew=<ms> fakes a device clock; ?every=<ms> sets the sync interval
just test capture    # one feature's tests
just test-all        # everything native, including the convergence property test
just types           # typeshare -> web/types.ts
```

Needs rustup with `wasm32-unknown-unknown`, `wasm-bindgen-cli` 0.2.130, `just`, and a wasm-capable clang
(wasi-sdk in `~/.cache/roji/wasi-sdk-*`; sqlite-wasm-rs compiles SQLite's C).

## What is here

- `crates/domain`: Task fields, `Hlc`, `Origin`, `Op`, `Change` (no delete).
- `crates/sync`: the blocking `Store` trait, `apply` (merge key = hand first, then HLC), clocks, an in-memory store,
  and a proptest: two devices + server, clocks skewed up to ±1 h, random push/pull/engine order, 2,000 cases.
- `crates/store-sqlite` (rusqlite natively, sqlite-wasm-rs + sahpool OPFS VFS on wasm), `crates/store-postgres`
  (blocking `postgres` crate, called through `spawn_blocking`).
- `features/capture/core`, `features/today/core`: pure `handle` and `view`, depending only on `domain`.
- `crates/device`: the facade (`dispatch`, `query`, sync hooks), JSON in and out; `crates/device-web`: wasm-bindgen
  export used by `web/worker.js`. Subscribe is done in the worker (re-query after every write or pull).
- `server`: Authority push/pull on Postgres, an rmcp streamable-HTTP `capture` tool behind a bearer token,
  `/debug/engine` to fake a model engine, static files.

## Findings

**Verdict: both risky parts hold. ADR 0002 and ADR 0003 stand; no fallback to PowerSync or tsify is needed.**
Four things the build has to handle are listed under each part.

### 1. Browser storage: sqlite-wasm-rs on OPFS (sahpool VFS) in a dedicated worker. Holds.

| Measure (desktop headless Chromium) | Result |
|---|---|
| First Today drawn, cold start (fresh profile) | 171–191 ms |
| First Today drawn, warm start (reload) | 71–73 ms |
| Capture round trip (page → worker → SQLite → view back) | median 8–9 ms, p95 8.5–18 ms |
| wasm size | 1.42 MB raw, 587 KB gzip |
| Survives reload / browser restart | yes / yes |
| Page closed mid-write (3,000-capture burst) | opens fine; the first ~100–110 captures are kept, a clean prefix (one transaction each) |
| Browser SIGKILLed mid-write | opens fine; same clean prefix |

- **Two tabs:** the sahpool VFS allows one owner. With a Web Lock around it, the second tab waits ("open in another
  tab") and takes over cleanly when the first closes. **But a capture typed into the waiting tab was lost.** The
  build must route commands from a non-owner tab to the owner (BroadcastChannel to the lock holder) or hold them
  in the page until it gets the lock.
- **OPFS fails to start** (simulated by removing `getDirectory`): a clear error, then nothing works. The build
  needs a fallback that does not lose a capture, e.g. send captures straight to the server while online, and say
  so; never a silent in-memory database.
- Building needs a clang that targets wasm (sqlite-wasm-rs compiles SQLite's C); wasi-sdk works.

### 2. The facade: JSON messages over a Web Worker. Holds.

- `dispatch` / `query` / sync hooks as JSON strings through wasm-bindgen; feature crates carry no binding code.
  `subscribe` lives in the worker (re-query after each write or pull), which was enough.
- **typeshare copes, with small pinches:** it rejects `#[serde(tag)]` on a unit-only enum; two features that each
  export a `Command` produce two TypeScript `Command` types that collide (messages need unique names, e.g.
  `CaptureCommand`); every `u64` needs `#[typeshare(serialized_as = "number")]` and must stay under 2^53.

### 3. Sync and convergence. Holds.

- The proptest (two devices and a server, clocks skewed up to ±1 h, random edit/push/pull/engine order, 2,000
  cases) passes, and fails when the merge key is broken (checked by mutation).
- Live: two browsers with clocks at −1 h and +1 h, both offline, both rename the same task and capture; back online
  both browsers and the server show the same list. A model-engine title set afterwards did not override the
  hand-set title.
- **"Later edit wins" means later by the device clock.** The rename made on the −1 h device *one second after* the
  other one lost, because its clock was two hours behind. The losing value is kept in the op log, but the user
  would see their latest edit undone. The build should correct each device's clock by the server's offset
  (measured on every sync) before stamping ops.

### 4. One blocking Store seam on the server. Holds.

The blocking `postgres` client behind a mutex, called via `spawn_blocking`, runs push, pull and MCP. It is built
off the async threads because the crate runs its own runtime. One mutex serializes writes, so the pull cursor has no
gaps; with concurrent writers, sequence numbers could commit out of order. Revisit if the server ever writes in parallel.

### 5. MCP capture. Works.

rmcp 3.12 streamable HTTP behind a capture-only bearer token. The tool calls the same `capture::handle` and the
task reached both browsers within one sync interval. rmcp's DNS-rebinding check needs `host:port` in `allowed_hosts`.

### 6. Agent loop

- `just test capture` after a one-line change: **~0.22 s**. All native tests after a `domain` change: 13.9 s
  (the proptest takes ~2 s of that).
- **Adding a field is not "domain plus one feature" yet:** every store's `tasks()` and field-name mapping know the
  fields (domain, store-sqlite, store-postgres, the in-memory store). The build should store field rows generically
  and fold them into a Task in `domain`.

### Not tested here

The phone (start-up and capture on the Android installed web app, share target), which waits for HTTPS the phone
trusts; offline for a real day (minutes only; nothing here depends on duration); Svelte in feature folders and
the architecture test (`tools/arch`); the UniFFI side test from Kotlin.
