# Models behind swappable engines; agents only through scoped MCP; Roji reads no mailbox

Everything in Roji that has to happen every time (filing, splitting, effort, task traits, importance, breaking tasks into checklist steps) runs inside Roji as an **engine**. An engine is set in config to rules, a generative model (`llm:<model>`) or a decision model (`decision:<model>`). Generative models are reached through one OpenAI-compatible endpoint, a self-hosted OmniRoute gateway, and must return typed output that Roji validates. A reply that fails validation leaves the task unfiled. Decision models such as TypeSafe's Jev have their own API, so Roji calls their REST API directly rather than the gateway, with the model version pinned. (Amended by ADR 0002: the server is Rust, and Jev's SDK exists only for TypeScript and Python.) The trial starts with one cheap generative model (Claude Haiku) on every model engine and adds Jev later. When a model is unavailable, an engine falls back from the decision model to the generative model and then to rules or "unfiled", and capture never waits. Ranking Today uses rules only.

Outside **agents** may only reach Roji over MCP, and agent preparation is left to them. Their tokens are scoped to capture only, capture + read, or full access. Every agent write carries its origin, can be undone, and never counts as hand-set. Roji sends no push events; agents poll.

**Roji does not read a mailbox.** Mail is the main route for prompt injection. If tasks from email return after the MVP, a separately hardened agent reads the mail and hands tasks in with a capture-only token.

## Considered options

- **AI only in outside agents, with Roji as a lean task layer.** Rejected: filing and the other engines would depend on a separate system being set up and running, and MCP sampling is deprecated, so Roji can't borrow an agent's model.
- **Roji reading mail itself (IMAP or Gmail plus a model).** Rejected: it would put untrusted mail text, and the mailbox credentials, inside the app that holds every task.
- **Native provider SDKs, or a single hosted router.** Rejected for generative models: a gateway the user hosts keeps providers swappable in config. The exception is decision models, because no gateway speaks their API.
