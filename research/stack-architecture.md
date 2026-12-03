# Roji: architecture recommendation

Date: 2026-12-03. Status: a recommendation for the planning map (issue #43). Nothing in the repository was changed.

It uses the terms of `GLOSSARY.md` for the domain and of the codebase-design skill for structure: **module**, **interface**, **depth**, **seam**, **adapter**, **leverage**, **locality**.

## How to read the evidence

Five research subagents gathered the 2025-2026 sources cited here. I did not re-read the sources myself, so every version number and quote is second-hand to me. The subagents marked what they read directly and what they could not open; the items the design leans on that stayed unverified are listed in section 10. The "already settled" facts in the brief were not re-checked.

## The recommendation in one page

1. **One repository, feature-first.** The top level has `features/` (one folder per slice, named after glossary terms), `crates/` (a small set of shared deep modules), and `apps/` (one composition root per shell, plus the server).
2. **A feature is a folder that holds every tier of itself:** a pure Rust core crate, an optional pure Rust server crate, and its views for each shell. A feature never depends on another feature.
3. **Features decide; hosts do.** All feature code is synchronous, pure Rust: a command and the current state go in, a list of changes comes out. No feature can open a database, call the network or read the clock. All I/O sits in the shared modules and the composition roots.
4. **Sync is a deep module, not a tier of each feature.** A feature contains no sync code, no storage code and no migration. It returns changes; the `sync` module turns them into ops, merges, stores and ships them.
5. **One facade for every shell:** `dispatch(command)`, `query(query)`, `subscribe(query)`. Messages are serde types sent as bytes. No Crux. UniFFI is only a transport for those few calls.
6. **Views are computed in Rust and drawn natively.** Web is Svelte 5; Android is Compose; Linux is GTK4 with libadwaita; iPhone stays the installed web app until that stops being enough, then SwiftUI. No view code is shared between them.
7. **Module edges are enforced by Cargo and one architecture test,** not by prose. `scripts/check` stays the single entry point.
8. **Tooling is plain:** a Cargo workspace, pnpm, `just` for tasks, `mise` for pinned tool versions. No moon, Nx, Bazel or Buck2.

## 1. Repository layout

```
roji/
├── AGENTS.md              the map: commands, the few rules, glossary term → module (under 100 lines)
├── GLOSSARY.md
├── Cargo.toml             virtual workspace: crates/*, features/*/core, features/*/server,
│                          features/*/linux, apps/server, apps/*/bridge, tools/*
├── rust-toolchain.toml  mise.toml  justfile  clippy.toml  deny.toml
├── package.json  pnpm-workspace.yaml        apps/web, packages/*
├── scripts/check          the one check; calls `just check`
├── design/                tokens.json, the source for CSS variables, the Compose theme and GTK CSS
├── docs/adr/  docs/agents/
│
├── features/              one folder per slice
│   ├── capture/           Capture, splitting, found dates and links
│   ├── filing/            Filing, Proposal, Area, Project
│   ├── tasks/             Task, Checklist, Dropped, finishing, restoring a lost value
│   ├── today/             Today, Not today, Shade, Started, Fixed day, Deadline
│   ├── effort/            Effort, plus the traits and importance engines
│   └── focus/             Focus view, Focus session, Footprints
│
├── crates/                shared deep modules, flat
│   ├── domain/            the glossary in code: Task, Area, Project…, the field table, Change, World
│   ├── sync/              op log, hybrid logical clocks, merge, history, Replica, Authority, the Store seam
│   ├── store-sqlite/      Store adapter: rusqlite (a file natively; OPFS sahpool on the web)
│   ├── store-postgres/    Store adapter: PostgreSQL
│   ├── engine/            the engine seam: config grammar, Outcome, rules, briefs, fallback order
│   ├── models/            server only: the Model seam, adapters llm (OmniRoute), decision (Jev REST), fake
│   ├── identity/          server only: who is acting, devices, the three token scopes
│   ├── mcp/               server only: rmcp host, scope gating, source stamping
│   └── device/            the device runtime and the facade every shell calls
│
├── apps/
│   ├── server/            the one server binary: axum, job runner, config; mounts sync, MCP, features
│   ├── web/               Svelte 5 shell: routes, service worker, worker bootstrap, the TypeScript core client
│   │   └── bridge/        Rust cdylib: `device` exported through wasm-bindgen
│   ├── android/           later: Compose shell; bridge/ holds the UniFFI crate
│   ├── linux/             later: GTK4 shell, links `device` directly
│   └── desktop/           far future: Tauri wrapper of apps/web for Windows and macOS
│
├── packages/ui/           web building blocks drawn from the design tokens
└── tools/arch/            the architecture test
```

The slice list follows the glossary's own headings (Grouping, Dates, Working with Roji, The day, Working on a task, Outside Roji). It is a starting cut. `effort` is a placeholder name: traits and importance have no glossary term yet.

Two layout choices need a reason.

- **Feature-first, not tier-first.** Crux's examples and the classic monorepo advice (Stewart, 2017) put languages at the top. PostHog and Nx put products at the top, and PostHog's `products/<name>/{backend,frontend,mcp}` is the closest published match to what the brief asks for. Feature-first is the only layout in which "everything about Capture" is one directory an agent can read whole.
- **Native shells live inside the feature folder too** (`features/capture/android/`, `features/capture/linux/`). Cargo and pnpm accept members anywhere. Gradle does too, through `projectDir`, though it is less conventional, and PostHog admits this kind of friction. This choice is cheap to reverse (it is a directory move), so it needs no ADR.

## 2. How a feature is sliced

### One slice, end to end

```
features/capture/
├── AGENTS.md                 under 40 lines; loaded by the agent when it touches this folder
├── core/                     crate roji-capture: pure, builds for wasm32 and native
│   ├── Cargo.toml            depends on roji-domain and roji-engine; nothing else of ours
│   ├── src/
│   │   ├── lib.rs            the interface: Command, handle(), react(); the rest is private
│   │   ├── found.rs          rules that read dates, times and links, in English and German
│   │   └── split.rs          the splitting rules engine
│   └── tests/
│       ├── capture.rs        tests at the interface: command and state in, changes out
│       └── snapshots/        phrase → found date, one snapshot file per language
├── server/                   crate roji-capture-server: pure, only what a device never needs
│   ├── src/lib.rs            the MCP tool `capture` (scope: capture only); the splitting brief
│   │                         (prompt and JSON schema) for the model engine
│   └── tests/                the tool and the brief checked against recorded model replies
├── web/
│   ├── index.ts              the only file apps/web may import
│   ├── QuickAdd.svelte
│   ├── share.ts              a shared text or link → a Capture command
│   └── capture.spec.ts       Playwright against the real wasm core
├── android/                  later: Compose quick-add and the share intent
└── linux/                    later: GTK quick-add
```

What is absent matters as much. The slice has no sync code, no storage code, no migration, no HTTP handler for clients, and no mapping types between tiers.

### What happens when the user captures a thought

1. The shell calls `dispatch(Command::Capture(...))` with an ID made on the device.
2. `device` asks `capture::handle` for the changes. The function is pure.
3. `device` passes the changes to `sync`, which stamps them, stores them as ops and merges them. Capture is saved at this point and never waits for anything else.
4. `device` runs each feature's `react` on what was committed. The rules engines for splitting and Filing answer here, as engine-set values.
5. Subscribed queries are re-run, and the shell receives the new Today view.
6. When there is a connection, `sync` pushes the ops. The server validates them, assigns sequence numbers and queues model engines. Their results come back as ops like any other.

An Agent's capture over MCP calls the same `capture::handle` on the server with a different origin. That is how "agent writes go through the same path" holds literally.

### What is shared, and why each is a deep module rather than a layer

A layer is something every feature must reach through and every agent must read. A deep module is something a feature uses through a small interface without reading inside. The test for each shared module: does a feature author need to open its implementation? For these, no.

| Module | Small interface | What it hides |
|---|---|---|
| `domain` | `Task` and friends, the field table, `Change`, `World`, `Ctx`, `Origin` | How typed values become fields and back. It is the one shared module agents do read, so it holds declarations only. |
| `sync` | `Replica`, `Authority`, `Store` | Hybrid logical clocks, the merge policy, history and restore, idempotency, cursors, the wire protocol, validation |
| `store-sqlite`, `store-postgres` | they satisfy `Store` | Schemas, migrations, the OPFS setup, multi-tab handling, transactions |
| `engine` and `models` | `Rules`, `Brief`, `Outcome` | Config parsing, the fallback chain, model calls, schema validation, where a value came from |
| `identity` | `authenticate(request) → Actor` | Sign-in, devices, token hashing, the three scopes |
| `mcp` | `Tool { name, scope, run }` | rmcp, the transport, hiding tools by scope, stamping the source |
| `device` | `dispatch`, `query`, `subscribe`, `sync` | Wiring features together, running reactions, subscriptions, the sync loop |

`domain` is the honest exception to "nothing shared needs reading". A to-do app has one central entity, and nearly every slice reads the Task. Pretending each feature owns private fields would produce the failure reported for vertical slices with agents: duplicate data structures across slices (Farry, InfoQ, 2026-02-03). So the Task's fields are declared once, in one file, and that file is kept to data: no behaviour beyond construction and validation.

Adding a field (say a new date on a Task) is one line in `domain` plus the feature that uses it. There is no migration, no sync code and no server code to touch, because the stores keep fields generically.

## 3. Seams and adapters

A seam exists only where two adapters exist today or will at the MVP.

| Seam | Adapters | Why it is real |
|---|---|---|
| `Store` | SQLite, PostgreSQL, in-memory | Three from day one. The web's OPFS risk sits behind it. |
| `Transport` (sync push and pull) | browser fetch, native HTTP, in-process loopback | The loopback adapter lets a test run two devices and a server in one process. |
| `Model` | `llm:<model>` through OmniRoute, `decision:<model>` through Jev's REST interface, fake | Settled in ADR 0001. |
| `Rules` versus model engines | rules in the core, a brief run on the server | Swappable in config by design. |
| `Clock` | system clock, fixed clock for tests | Today, Shade and clocks for merging all depend on time. |
| The bridge under the facade | worker `postMessage`, UniFFI, direct Rust call | One per shell family. |

Not seams, because only one adapter exists: a `Feature` trait (the composition root simply names each feature, which is greppable), a repository per feature, a general "platform effects" bus, and a job-queue interface. Add the effects bus when a second shell needs an effect the first handles differently.

### Interface sketches

These show shape and rules, not final signatures.

**`domain`: everything a feature author must learn.**

```rust
pub struct Task { pub id: TaskId, pub title: String, pub area: Option<AreaId>,
                  pub fixed_day: Option<Day>, pub deadline: Option<Day>, /* … */ }

pub enum Origin { Hand, Engine(EngineName), Agent(Source) }

pub mod field {                      // one line per field: its name, type and merge rule
    pub const AREA:    Field<Task, Option<AreaId>> = Field::last_writer("area");
    pub const DROPPED: Field<Task, Option<Moment>> = Field::sticky("dropped").hand_only();
}

pub struct Change(/* private */);    // set a field, create an entity, restore a lost value
impl Change {
    pub fn create<E>(id: Id<E>) -> Change;
    pub fn set<E, T>(id: Id<E>, field: Field<E, T>, value: T) -> Change;
    pub fn restore<E>(id: Id<E>, version: VersionId) -> Change;
}                                    // there is no delete

pub trait World {                    // read-only view of the current state
    fn task(&self, id: TaskId) -> Option<Task>;
    fn open_tasks(&self) -> Vec<Task>;
    fn areas(&self) -> Vec<Area>;
    fn finished(&self, days: DayRange) -> Vec<Task>;
    fn sessions(&self, days: DayRange) -> Vec<FocusSession>;
}

pub struct Ctx { pub now: Moment, pub zone: TimeZone, pub origin: Origin, /* config */ }
```

Rules that are part of the interface: `Change` cannot express a hard delete, so no feature can lose a Task. A `hand_only` field (Dropped) rejects any origin but `Hand`. Lists that people reorder (Checklist steps, the order of Today) are entities with order keys, not array fields, because last-writer-wins on an array loses concurrent edits.

**A feature: the same three functions every time.**

```rust
// features/today/core/src/lib.rs
pub enum Command { NotToday { task: TaskId }, Reorder { task: TaskId, after: Option<TaskId> } }
pub fn handle(command: Command, world: &dyn World, ctx: &Ctx) -> Result<Vec<Change>, Refusal>;
pub fn react(committed: &Committed, world: &dyn World, ctx: &Ctx) -> Vec<Change>;   // rules engines
pub fn today(world: &dyn World, ctx: &Ctx) -> TodayView;                            // a view
```

All three are pure and synchronous. A test builds a `World` from a few lines of fixture, calls the function and compares the result. No adapter, no fake, no runtime.

**`sync`: what the two hosts learn.**

```rust
pub struct Replica<S: Store> { /* on a device */ }
impl<S: Store> Replica<S> {
    pub fn commit(&mut self, changes: Vec<Change>, origin: Origin, now: Moment) -> Result<Committed, StoreError>;
    pub fn world(&self) -> impl World + '_;
    pub fn sync_once(&mut self, transport: &dyn Transport) -> SyncReport;   // push, then pull by cursor
}

pub struct Authority<S: Store> { /* on the server */ }
impl<S: Store> Authority<S> {
    pub fn accept(&mut self, actor: &Actor, ops: Vec<Op>) -> Vec<Verdict>;  // validates, assigns sequence numbers
    pub fn pull(&self, after: Cursor, limit: usize) -> Page;
    pub fn commit(&mut self, changes: Vec<Change>, origin: Origin, now: Moment) -> Result<Committed, StoreError>;
    pub fn world(&self) -> impl World + '_;
}

pub trait Store { /* blocking; scoped to one owner's data: append ops, read and write field state,
                     read entities, get and set the cursor, all inside one transaction */ }
```

Rules that are part of the interface:

- `commit` is atomic and durable before it returns. It never needs the network.
- Ops are idempotent by ID, so pushing twice is safe.
- Merge order is total: origin class first (a hand-set value beats an engine's or Agent's), then the hybrid logical clock, then the device ID. A total order is what makes every device converge.
- Sticky fields (finished, Dropped) survive a concurrent edit.
- The losing value is kept as a version and can be restored. No conflict ever reaches the user as a dialog.
- `accept` refuses an op whose scope is too narrow, whose field is `hand_only` but whose origin is not `Hand`, or whose clock is too far ahead.
- How rows are laid out (a row per entity with per-field clocks, or a row per field) is the adapter's secret.

**`device`: the facade every shell calls.**

```rust
impl Roji {
    pub fn open(config: DeviceConfig, store: impl Store, clock: impl Clock) -> Result<Roji, OpenError>;
    pub fn dispatch(&mut self, command: Command) -> Result<(), Refusal>;   // saved when it returns
    pub fn query(&self, query: Query) -> View;
    pub fn subscribe(&mut self, query: Query, on_change: impl Fn(View) + 'static) -> Subscription;
    pub fn sync(&mut self, transport: &dyn Transport) -> SyncReport;       // the shell decides when
}
```

`Command`, `Query` and `View` are enums with one variant per feature. Across a bridge the same calls carry JSON bytes, so the bridge has about four functions and does not grow when features do.

**`engine`: the seam that makes engines swappable.**

```rust
pub enum Outcome<T> { Decided(T), Unsure }                    // Unsure: Roji does not file
pub trait Rules<I, O> { fn decide(&self, input: &I) -> Outcome<O>; }       // device and server
pub struct Brief<I, O> { /* engine name, prompt builder, JSON schema of O */ }   // server only
pub struct EngineConfig { /* per engine: rules | llm:<model> | decision:<model>, in fallback order */ }
```

`models` runs a `Brief` down the configured chain (decision model, then generative model, then rules). A reply that fails schema validation counts as `Unsure`. `Model::ask` is the only asynchronous interface in this list.

### One consequence worth stating: the Store is blocking, on the server too

The server calls the Store inside `spawn_blocking`. Async stays at the server's edges: HTTP, MCP and the model gateway. This buys one `Store` interface, one conformance suite, and feature and sync code that is identical on a device and on the server, with no `Send` bounds that differ between wasm and native. matrix-rust-sdk carries that conditional-async cost throughout. The alternative is two store interfaces (blocking on devices, async on the server) that share only the pure merge function. Throughput is not a concern for a homelab. This is a hard-to-reverse choice, so it gets an ADR and is tested in the spike.

## 4. Containing chaos

### Enforced mechanically

1. **Crates are the only hard edge Rust has.** Each feature core and feature server is a crate. What it may use is what its `Cargo.toml` lists.
2. **One architecture test** in `tools/arch` reads `cargo metadata` and fails the build when:
   - a feature depends on another feature;
   - a feature core depends on anything of ours except `domain` and `engine`, or a feature server on anything except its own core, `domain`, `engine` and `mcp`;
   - a feature pulls in a third-party crate that is not on the allowlist (the list has no runtime, network, database or filesystem crate);
   - a crate is named `common`, `utils` or `shared`;
   - a crate does not opt into the workspace lints (Zed's `package_conformity` check does the same);
   - a glossary term has no owning module in the root map, or the map names a folder that does not exist.
   Each failure message says what to do instead, because agents act on the message (OpenAI's harness post; Böckeler).
3. **Every feature core is built for wasm32 in `scripts/check`.** Code that needs threads, files or sockets does not compile.
4. **Workspace lints and one root `clippy.toml`:** `unsafe_code` forbidden outside the bridges, `unreachable_pub` on, and `disallowed-methods` for reading the system clock or a random source. Time enters only through `Ctx`.
5. **On the web,** dependency-cruiser fails the check if `features/x/web` imports another feature or reaches past `index.ts`. Svelte is compiled in runes-only mode, so older Svelte syntax is a compile error.
6. **Generated types are checked in.** `scripts/check` regenerates the TypeScript types from Rust and fails on a difference. A change to any feature's interface therefore shows up as a diff in review, and a mismatch between Rust and a shell is a type error.

I rejected cargo-pup and dylint for this: both need a pinned nightly compiler, and Bitwarden's lint script carries a long workaround for dylint. A `cargo metadata` test is ordinary Rust.

### Why a bad feature stays contained

A feature can only do one thing to the world: return a list of `Change`s. `sync` checks each against the field table and the origin rules, on the device and again on the server. So the trust-first rules of the map (Roji never removes, hides or loses a Task; only the user drops one) are held by `domain` and `sync`, not by each feature behaving well.

To rewrite a bad feature, delete `features/x/core/src/` and write it again behind the same commands, views and fields. Its interface tests still apply. No other crate recompiles differently, because none depends on it.

Review effort follows from this. Changes to `crates/domain`, `crates/sync` and `tools/arch` are the skeleton and get a human's eyes (label them `ready-for-human`). Feature internals can be merged on a green check.

### The deletion test

| Module | If deleted | Verdict |
|---|---|---|
| `sync` | Every feature reimplements clocks, merge and history, each differently | Keeps its place |
| `domain` | Each feature redeclares the Task; the copies drift | Keeps its place, as declarations only |
| `engine` and `models` | Filing and splitting each grow their own config, fallback and validation | Keeps its place (two engines at the MVP) |
| `device` | Each shell wires features, reactions and subscriptions itself, three times over | Keeps its place |
| `identity`, `mcp` | Scope checks and source stamping scatter over every tool | Keep their place |
| A feature's `server` crate with nothing in it | Nothing changes | Do not create it until the feature has a tool or a brief |
| A repository per feature, a mapping layer between tiers, a `Feature` trait | Nothing changes | Not built |

## 5. Agent ergonomics

**Finding the module.** The root `AGENTS.md` carries a table from glossary term to folder, and the architecture test keeps it true. Folders are named after glossary terms, so a ticket that says "Filing" leads to `features/filing/`. Tickets name terms, not file paths (Pocock: paths "go stale fast").

**Per-module docs.** Each feature and shared crate has an `AGENTS.md`, not a `MODULE.md`. The name matters: Claude Code and Amp load a nested `AGENTS.md` by themselves when the agent touches a file in that folder, while a `MODULE.md` is only read if the agent thinks to. Codex loads the chain from the root to its starting directory, so the root file says "read the `AGENTS.md` of the module you are changing". Each is under 40 lines and holds only what the code cannot show:

- one sentence of purpose, in glossary terms, and the terms the module owns;
- the rules of the interface that types cannot express;
- the test command;
- gotchas, each added after an agent actually got it wrong (Hashimoto's rule).

It does not describe the file layout or restate code. The ETH study (arXiv 2602.11988) found that context files do not raise success and add about 20% cost, and that overviews do not help agents find files; Anthropic's current docs call layout descriptions outdated advice. Where a rule can be a lint or a type, it is one, and the prose line is deleted (Tan: "The instruction is the symptom").

**Scoped commands.** `just test capture` runs the Rust tests of `roji-capture` and `roji-capture-server` through cargo-nextest and the web tests under `features/capture/web`. `just check capture` adds formatting, clippy and the wasm build for that slice. `scripts/check` runs everything. A feature core depends on two small crates and no runtime, so its loop is short; this is the main defence against Rust's slow compile, which Huntley names as the cost of using Rust with agents.

**How much an agent reads.** For "change how Filing treats a Task with a Fixed day": the root map, `features/filing/AGENTS.md`, the few files of `features/filing/core/src/`, and the field table in `domain`. It reads nothing of `sync`, the stores, `device`, the server or any other feature.

**Code habits that help agents** (Ronacher, 2026-02-09): import a name from where it is declared, no re-exporting preludes, no custom procedural macros beyond serde and the type generator, plain functions.

## 6. Shell strategy

### Crux or UniFFI: neither as a framework

Use the hand-written facade of section 3. Reasons:

- Crux's core "must remain side-effect-free", but Roji's core owns SQLite. On wasm Crux's effect router does not run at all, so the core would sit outside Crux's model on the MVP platform.
- Crux removed its Capability interface (0.17, March 2026), replaced UniFFI with BoltFFI (0.19, June) and removed serde type generation (0.21, September). BoltFFI is one year old with one main author.
- Photoroom kept Crux's ideas and hand-wrote the bridge in "about a day". Proton Authenticator uses a pure core, a UniFFI crate and a wasm-bindgen crate, with no Crux.

What to keep from Crux: events in, views out, a core testable without any shell.

Messages cross every bridge as JSON bytes, and TypeScript, Kotlin and Swift types are generated from the Rust types with typeshare. This differs from Bitwarden and Proton, who export typed records through UniFFI and tsify. I chose bytes because the bridge then stays at four functions however many features exist, feature crates carry no binding-specific derives, and UniFFI's 0.x churn and per-call overhead touch one small crate. The cost is that typeshare supports a subset of serde (Photoroom forked it). If the subset pinches in the spike, fall back to tsify on the web and UniFFI records on Android.

### Web: Svelte 5, client-only, built with Vite

- The core runs in a dedicated worker because the OPFS sahpool VFS requires one. The page never touches wasm; a small TypeScript core client wraps `postMessage`.
- Svelte's compiled, fine-grained updates and built-in transitions suit calm, smooth motion on a mid-range phone, and the bundle is small.
- Rejected: **Solid 2** (stable since 2026-11-17 with several 1.x functions removed, so agents will write the old ones); **React 19** (best known to agents, but heavier and coarser; it is the fallback if agents struggle with Svelte); **Leptos and Dioxus** (both mid-churn, and because the database must live in a worker the UI would be a second wasm instance anyway).
- No SvelteKit: there is no server rendering, and three routes do not need it.
- A shared text or link arrives at the service worker, which cannot open the database while a tab holds it. It stores the payload in a small queue, and the page turns each into a Capture command with a ready-made ID.
- One tab owns the database. Other tabs reach it through a lock and a channel (Web Locks with BroadcastChannel, or a SharedWorker). This is planned from day one.

### Android, iPhone, Linux, Windows and macOS

- **Android (MVP):** the installed web app with a share target. **Later:** Jetpack Compose over the UniFFI bridge.
- **iPhone:** the installed web app first. WebKit still has no share target (bug 194593 is open), so capture on iPhone is by opening the app. When that hurts, write a thin SwiftUI shell over the same facade. Not Compose Multiplatform: JetBrains' own guidance leaves navigation and system effects to native views.
- **Linux:** gtk4-rs with libadwaita, structured with Relm4, linking `device` as an ordinary Rust crate with no bridge. The floating focus window (the brief's Ishi, after the MVP) is a normal window with a stable app ID, plus a documented Hyprland rule for float and pin; add gtk4-layer-shell only if it must sit above fullscreen windows. A global shortcut goes through the GlobalShortcuts portal. Rejected for Linux: Tauri (WebKitGTK is its weak point on Wayland, and its layer-shell route relies on an unmaintained GTK3 crate), Slint and iced (no first-party layer-shell), GPUI (frozen outside Zed), Compose desktop (no native Wayland yet).
- **Windows and macOS:** wrap `apps/web` in Tauri 2 with the native core. GTK is foreign there, and WebView2 and WKWebView are sound. The TypeScript core client gains a second transport at that point.

### How much UI is honestly shared

- **Shared by everything:** all state, rules and views-as-data in Rust; the design tokens; the generated types.
- **Shared between web, Windows and macOS:** the Svelte views.
- **Not shared:** the views on Android, iPhone and Linux.

Because Rust computes the view (which Tasks are clear, which are faded, in what order), a native feature view is a few files that draw a list and send commands. Every team with a Rust core that the research found (Proton Mail, Bitwarden, Element X, 1Password) writes views natively. They differ only on whether the view model lives in Rust; here it does.

## 7. Build, test and CI

- **Build:** one Cargo workspace; pnpm for the web; Gradle only inside `apps/android`. `rust-toolchain.toml` pins Rust; `mise.toml` pins node, pnpm, just, cargo-nextest, wasm-bindgen-cli, cargo-deny and typeshare. The wasm build is `cargo build` for wasm32, then wasm-bindgen-cli, then wasm-opt, as Bitwarden does. No wasm-pack.
- **Tasks:** a `justfile`. libsignal and Crux use `just`; matrix-rust-sdk and Zed use an xtask crate; none of the six polyglot Rust repositories examined uses moon, Nx, Turborepo, Bazel or Buck2. moon does not replace Cargo, and Nx has no first-party Rust support.
- **`scripts/check`** keeps its place and calls `just check`: the secret scan, formatting, clippy, the architecture test, all Rust tests through nextest, the wasm build, regeneration of types with a diff check, the web checks (svelte-check, dependency-cruiser, unit tests), a Playwright run, and cargo-deny for licences and advisories.
- **Test strategy, by where bugs would hurt:**
  - `sync`: property tests that run random interleavings of ops over several devices and a server, with skewed clocks, and assert that all converge and that the conflict policy holds. This is the most valuable test asset in the repository.
  - Stores: one conformance suite run against the in-memory, SQLite and PostgreSQL adapters, so all three provably behave alike. PostgreSQL is a real throwaway instance (a container locally, a service in CI).
  - Features: tests at the interface, plus snapshot tests for rules such as date reading in English and German.
  - Shells: a few Playwright flows per feature against the real wasm core.
  - Mocks only for what Roji does not own: the model gateway and Jev.
- **Affected-only testing:** not yet. When the full run is slow, compute changed packages and run `cargo nextest run -E 'rdeps(<package>)'`.
- **CI:** the existing workflow, still one job that runs `scripts/check`, with a Rust cache, a PostgreSQL service and a longer timeout than today's ten minutes.

## 8. Risks, the first spike, and ADRs

### Risks

1. **Web storage.** sqlite-wasm-rs released 0.7.0 on 2026-12-02 and moves quickly; the sahpool VFS allows one connection, needs a worker and fails if another tab holds the pool. Upstream SQLite's version wipes storage on a failed start unless told not to; whether the Rust port does is unknown. The server is authoritative, so the true exposure is ops captured offline and not yet pushed.
2. **Own sync.** "A hand-set value wins whatever its time" is more than plain last-writer-wins. It converges only if the order is total, which the property tests must show. PowerSync remains the fallback.
3. **Rust with agents.** About 1.3 times the tokens, and slow compiles slow every loop. Small pure feature crates and scoped commands are the answer; the spike measures whether they are enough.
4. **The facade is my design, not a proven pattern.** No project was found that uses the identical facade over both `postMessage` and UniFFI. Proton Authenticator is the nearest.
5. **`domain` is a hub.** Changing it recompiles every feature. It is small and changes less often than features do, but it is the place where a junk drawer could grow.
6. **Feature folders against toolchain habits.** Vite and Gradle prefer their own roots. The web half is proven in the spike; the Android half only when Android starts.
7. **Svelte 5 and agents.** Models still mix old and new Svelte syntax. Runes-only mode, svelte-check and Svelte's official agent docs reduce this.

### The first spike: Capture to Today, offline, on the web

Build one thin path through every tier. It is a prototype to learn from, not the first increment.

- `sync` with clocks, ops and the merge order; `store-sqlite` natively and in a worker on OPFS; `store-postgres`; the Authority with push and pull.
- `capture` (title only) and `today` (open Tasks in a trivial order) as two feature crates, with the architecture test in place.
- A Svelte page with quick-add, installed on an Android phone, with a share target.
- An MCP `capture` tool behind a capture-only token.

It must answer:

- **Speed:** time from opening the installed app to a Today drawn from local data on a mid-range phone; time for a Capture to be saved; size of the wasm file.
- **Storage:** two tabs open; the tab killed mid-write; the app offline for a day and then syncing; what happens when OPFS fails to start.
- **Convergence:** the property test passing with two devices, a server and skewed clocks.
- **Agent loop:** how long `just test capture` takes after a one-line change, and whether an agent can add a field to a Task by touching only `domain` and one feature.
- **Facade:** whether typeshare copes with the message types. A one-day side test calls the same facade from Kotlin through UniFFI.

If OPFS through sqlite-wasm-rs fails, try a second adapter behind the Store seam (the official SQLite wasm build) before falling back to PowerSync.

### Choices worth an ADR

**Feature-first repository with pure feature crates.** Each feature is a folder holding all its tiers; its Rust is pure and synchronous; a feature never depends on a feature; the edges are checked by a test. This shapes every later ticket and is costly to undo once several features exist.

**The facade and no Crux.** Every shell talks to the core through dispatch, query and subscribe with serde messages as bytes; views are computed in Rust; UniFFI and wasm-bindgen are transports. Changing this later means rewriting every shell.

**Field-level state with origins and no delete.** A Task is a set of fields declared once in `domain`, each with a merge rule; every op carries its origin; `Change` cannot delete; ordered lists are entities with order keys. This is the data model of sync and of every stored op, so it cannot be changed without migrating data on every device.

**One blocking Store seam for devices and server.** Feature and sync code run unchanged on both; the server calls the Store off its async threads. The alternative, two store interfaces, would be chosen now or not at all.

**Svelte 5 for the web shell.** The MVP's whole UI is written in it, and the Windows and macOS wrapper would reuse it.

**Native views per platform.** Compose, SwiftUI and GTK4 over the shared core, with Tauri only for Windows and macOS. Record this when the first native shell is scheduled, not now.

ADR 0001 should also be amended: Jev is reached through its REST interface, not an SDK.

Not ADR material, because they are cheap to change: `just` and `mise`, the placement of native views inside feature folders, the exact list of slices.

## 9. Where practitioners disagree, and what I chose

| Question | Positions | Choice and reason |
|---|---|---|
| Layers or slices | OpenAI's harness team layers every domain (Types → Config → Repo → Service → Runtime → UI) with forward-only edges. Bogard says shared layers "melt away" in slices, but that slices "remove guardrails". | Slices with a fixed shape and a human-owned skeleton (`domain`, `sync`). Both sides agree on isolation and mechanical enforcement, and that is the part adopted. |
| Many crates or few | Zed (255) and Bitwarden (65) use many; Cursor reports that many self-contained crates cut compile waiting for agents. matrix-rust-sdk uses 11 in layers. One research agent itself suggested modules inside a few crates. | A crate per feature. A crate is the only edge Rust enforces, and it gives each slice its own test command. `pub(crate)` leaks between sibling modules. |
| How much prose | Pocock invests in a glossary, ADRs and small nested files. Tan ranks prose last and bans comments. Steinberger keeps about 800 lines. The ETH study finds no gain and 20% more cost; Vercel found an index helped. | Small nested files with only what code cannot say, and a lint or type wherever one can replace a sentence. |
| Pure functions | Tan wants logic in pure functions behind a thin shell. Pocock calls pure functions "extracted only for testability" a smell. | Purity is the feature's interface, not a set of extracted helpers, so both are satisfied: tests cross the same seam callers do. |
| Test-first | Beck and Willison prescribe red-green. Böckeler measured no quality gain at 3 to 8.5 times the tokens. | Tests at the interface are required for every slice; writing them first is not. Property tests go where a bug would lose data. |
| Language | Ronacher recommends Go for agents; Huntley warns that Rust's compile time slows the loop; a 13-language benchmark put Rust at $0.54 against TypeScript's $0.62 for small programs. | Rust is settled. The design spends its effort on keeping the loop short. |
| Where state lives | Crux keeps I/O out of the core. Bitwarden and Proton Mail put storage and state in Rust. Element keeps presentation models native. | The core owns storage and computes views. Offline-first with one sync engine requires it. |
| Top level | Languages first (Stewart; Crux's examples) or products first (PostHog; Nx). | Features first, because the goal is a feature readable end to end. |
| Does structure matter | Lattner, Beck, Ronacher and Hashimoto say more than ever. Steinberger and Every barely read the code. | Both, by zone: feature internals are disposable and lightly reviewed; the skeleton is reviewed by a person. |

## 10. What stayed unverified

- All sources were read by subagents, several through a summarising fetch tool. Quotes should be checked before being reused.
- Lauren Tan's talk was available only as an editorial summary; no transcript.
- Whether the Rust sahpool VFS wipes storage when it fails to start.
- No measurement exists of crate count against agent loop time; Cursor's account is unquantified.
- Proton Mail's binding technology is not public.
- cargo-deny's `wrappers` could also restrict edges between workspace crates, but this was read from source and not run; the design does not rely on it.
- No published objection or pattern was found for Gradle modules placed in feature folders.

## Glossary gaps to raise in domain modelling

These concepts appear in the design but not in `GLOSSARY.md`: **engine** (used in ADR 0001), **origin** or source of a value, **hand-set**, the **op**, **traits** and **importance**, and the unit that owns a set of Tasks (one person now, more later). The README calls that unit a "space", which the glossary lists as a word to avoid for Area.

## Main sources

- Matt Pocock: "How To Make Codebases AI Agents Love" (aihero.dev, updated 2026-02-26); "A Complete Guide To AGENTS.md" (updated 2026-01-18); `mattpocock/skills` issues #95 and #458.
- Lauren Tan: "All Code Is Slop (Except Mine)", AI Engineer, 2026-11-14 (https://ai.engineer/talks/O_zcc6Xl12g-all-code-is-slop-except-mine); the pstack principles in `cursor/plugins`.
- OpenAI: "Harness engineering: leveraging Codex in an agent-first world", 2026-02-11 (https://openai.com/index/harness-engineering/).
- Anthropic: Claude Code memory and best-practices docs (https://code.claude.com/docs/en/memory); "How Claude Code works in large codebases", 2026-05-14.
- Gloaguen et al., "Evaluating AGENTS.md", arXiv 2602.11988 (v3, 2026-09-29).
- Armin Ronacher: "Agentic Coding Recommendations", 2025-06-12; "A Language For Agents", 2026-02-09.
- Mitchell Hashimoto: "My AI Adoption Journey", 2026-02-05. Birgitta Böckeler: "Harness engineering", 2026-04-02.
- Jimmy Bogard: "Vertical Slice Architecture", 2018-04-19. Farry, InfoQ, 2026-02-03. PostHog's monorepo layout doc.
- matklad: "Large Rust Workspaces", 2021-08-22; "Fast Rust Builds", 2021-09-04.
- Repositories read on 2026-12-03: bitwarden/sdk-internal, matrix-org/matrix-rust-sdk, signalapp/libsignal, mozilla/application-services, redbadger/crux, zed-industries/zed.
- Photoroom, "Building live collaboration in Rust", parts 2 and 3, 2026-01-14/15. Proton, "Authenticator in Rust", 2025-08-04.
- Crux changelog (0.17 to 0.21, 2026); sqlite-wasm-rs 0.7.0 (2026-12-02); WebKit bug 194593.
