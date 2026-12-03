# One repository of feature slices on a shared Rust core

Roji is one monolith in one repository: the server, the web app and every later app (Android, iPhone, Linux, and perhaps Windows and macOS). The repository is cut by **feature**, not by tier, so an agent can understand a feature end to end without reading the rest. `features/<name>/` holds every tier of that feature: a pure Rust `core/` crate, a `server/` crate (its MCP tools and model-engine briefs) only if it has one, the views for each shell (`web/`, later `android/`, `linux/`), its tests and a short `AGENTS.md`. Features are named after glossary terms.

**Features decide; hosts do.** A feature core is pure: a command and the current state go in, changes come out (`handle`), plus reactions for its rules engines (`react`) and view functions. It never opens a database, calls the network or reads the clock, and it holds no sync, storage or migration code. That lives in a small set of shared deep modules under `crates/`: `domain` (the Task and its fields, declared once, data only), `sync`, `store-sqlite`, `store-postgres`, `engine`, `models`, `identity`, `mcp` and `device`. The same feature code runs on the device and on the server; an agent's capture over MCP calls the same `handle` as the web app.

**Boundaries are enforced by the build, not by convention**, so a badly written feature stays inside its folder and can be rewritten alone. Each feature is its own crate and can reach only what its `Cargo.toml` lists. An architecture test (`tools/arch`, run by `scripts/check`) fails on a dependency between two features, a third-party crate outside an allowlist, a crate called `common` or `utils`, or a glossary term with no owning module. Every feature core must build for wasm32, and reading the system clock is banned by lint. Seams exist only where adapters vary: the store (SQLite, Postgres, in-memory), transport, model (OmniRoute, Jev REST, fake), clock, and the bridge under the device facade.

**Every app talks to the core through one hand-written facade**, `dispatch`, `query` and `subscribe`, with messages crossing as JSON and their types generated for TypeScript, Kotlin and Swift. The bridge underneath is a Web Worker on the web, UniFFI on Android and iPhone, and a direct Rust call on Linux. Views are computed in Rust and drawn natively per platform, so the logic is shared and the feel is native: Svelte on the web, Compose on Android, SwiftUI on iPhone, GTK4 with libadwaita on Linux, and a Tauri wrapper of the web app for Windows and macOS.

The server is a Rust modular monolith (axum, rmcp for MCP, a job queue in PostgreSQL). Because the server is Rust, Jev is called over its REST API rather than its SDK, amending ADR 0001.

## Considered options

- **TypeScript everywhere.** One language with the web UI and Jev's SDK, and agents do about as well in it. Rejected: the user wants one fast core shared by native apps on every device, and Rust is the language that compiles to all of them, wasm included.
- **Split by tier** (a server folder, a client folder, a database folder; or languages at the top, as Crux's examples do). Rejected: an agent working on one feature would have to read every tier's folder.
- **Crux** as the core framework. Rejected: it needs a core free of side effects, but Roji's core owns its local database for offline use; its effect handling does not run on wasm; and its interface broke three times in 2026.
- **One shared UI** (Flutter, Tauri or a Rust UI everywhere). Rejected: the apps should feel at home on each device.

## Consequences

- `domain` is the one shared module every feature reads, and a hub: a change to it rebuilds every feature, so it stays declarations only.
- The facade over both a Web Worker and UniFFI is a new design, not a proven pattern. The spike *Capture to Today, offline, on the web* tests it before build issues are sliced.
