# Offline-first with our own sync, merged field by field

Every Roji app works fully offline from the MVP on. Each device runs the shared core over a local SQLite database (rusqlite; in the browser, wasm with OPFS storage in a Web Worker), and the server keeps everything in plain PostgreSQL (with pgvector added only if vectors are ever needed). Both sit behind one `Store` seam, which is blocking on the server too, so feature and sync code are identical on a device and on the server.

Sync is our own: every change is an op in an append-only log, ordered by hybrid logical clocks. The server is the authority: it validates each op and gives it a sequence number, and devices pull what they miss by cursor. Agent writes and model-engine results travel the same path. Nothing is ever deleted; a `Change` has no delete, and Dropped is set only by hand.

**Conflicts merge field by field and never ask the user.** Edits to different fields both survive. On the same field the later edit wins, except that a hand-set value beats an engine's or an agent's value whatever its time. Done and Dropped survive a concurrent edit, which is still applied. The losing value is kept in the task's history and can be restored, so nothing is lost silently. Every value carries its origin, which is what makes this rule possible.

Rules engines run in the core on the device, so capture and Today work offline. Model engines run only on the server, so no model key sits on a device; their results sync back as values whose origin is the engine.

## Considered options

- **Online-first with an offline capture outbox.** Simpler, but sync is the hardest thing to add later, and the native apps should work offline.
- **PowerSync** (Apache-2.0 since November 2026). Its write model fits a server that owns the logic, and it is the fallback if our own sync fails. Rejected for now: its web client is JavaScript and its Rust SDK is native-only and in beta, so the core would not be shared on the web.
- **ElectricSQL, Zero, InstantDB, Triplit, Ditto.** Read-only sync, TypeScript servers that own the logic, stalled, or proprietary.
- **Document CRDTs** (Automerge, Loro, Yjs). They merge whole documents and fight relational queries and server-side validation; worth another look only if rich-text notes arrive.
- **Supabase.** Its generated API and row-level security assume the logic lives in the database and clients write tables directly; here the logic lives in the Rust core.

## Consequences

- "Hand-set beats engine whatever its time" is more than last-writer-wins; it converges only under a total order, which property tests must show.
- The browser storage layer (sqlite-wasm-rs) is young and allows one tab to own the database; it is the first thing the spike tests.
