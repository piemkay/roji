# Every record belongs to a person; sync is scoped by what each person can see

The trial is solo, but a second person (shared household tasks, separate work) must be addable without reshaping data or re-syncing devices. So from the MVP on, there is a **person** (one row in the trial) and every task has exactly one **owner**, the only person whose Today it can appear on. Areas and projects record who created them. Every value's origin names the person, or the engine, or the agent acting for one person, and agent tokens belong to a person.

Who can see a task: its owner, plus the **members** of its project if it has one, otherwise the members of its area. Sharing an area does not share its projects, a new project starts with only its creator, and a project's members must be members of its area. One server-side check ("can this person see this record?") gates every op and every sync stream, and each person syncs only what they can see. In the MVP that check reduces to "it's yours".

## Considered options

- **A space or household layer above areas.** Rejected: a level seen every day for a feature the trial doesn't use.
- **Sharing single tasks.** Rejected: a sharing decision on every capture is the friction Roji exists to remove.
- **Per-person state on shared tasks** (each person's own Today, shade and effort). Rejected: with one owner per task, that state belongs to the owner, so it stays on the task, and two people never both get "call the plumber" on Today.
- **Adding people later from scratch.** Rejected: the sync log is one stream today, and scoping it after devices hold data means re-syncing every device and re-checking every op.

## Consequences

- Built only when a second person arrives: member lists, invites and sharing UI, handing a task to someone else, and the rule that filing which would make a task visible to more people becomes a proposal rather than quiet filing.
- Left open for that effort: what happens to a person's tasks when they leave a project, and to a task whose owner can no longer see it.
