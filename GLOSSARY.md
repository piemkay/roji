# Roji

A calm personal task manager built for an ADHD brain: capture from anywhere, automatic sorting, a short suggested list for today, and a backlog nobody has to tend.

## Language

**Roji**:
The app, and the voice its suggestions come from. Roji has no assistant persona, and its AI has no name of its own.
_Avoid_: Sift, the assistant

**Focus view**:
The view inside Roji where you work on one task with a timer running.
_Avoid_: Ishi, the Bud, panel, companion

### Grouping

**Task**:
One thing to do. It may belong to an area and a project, or to neither.
_Avoid_: To-do, item, action

**Area**:
An ongoing part of life that never finishes, such as Work or Home. A task has at most one; having none is normal. Every area is either work or private.
_Avoid_: Context, category, space, list

**Project**:
A finishable outcome grouping the tasks that lead to it. It has at most one area, and its tasks share it.
_Avoid_: Goal, folder, sub-project

**Owner**:
The one person a task belongs to, and the only one whose Today it can appear on. Every task has exactly one; handing a task over changes its owner.
_Avoid_: Assignee, responsible, creator

**Member**:
A person an area or project is shared with. Members see the tasks in it, but sharing an area does not share its projects.
_Avoid_: Collaborator, participant, guest

**Checklist**:
The steps inside a single task. Steps are not tasks of their own.
_Avoid_: Subtasks, headings

### Dates

**Fixed day**:
The one day a task belongs to because of the world outside, such as an appointment or a birthday call. On that day it is always in Today; before it, never. A task has at most one.
_Avoid_: Planned day, start date, scheduled date, do date

**Deadline**:
The day by which a task must be done, separate from its planned day.
_Avoid_: Due date, due

### Working with Roji

**Capture**:
Getting a thought into Roji as a task, from anywhere, without deciding anything about it first.
_Avoid_: Add, create, inbox

**Filing**:
Roji putting a task into an area or project by itself. Filing is quiet and can be undone; when Roji is unsure, it doesn't file.
_Avoid_: Sorting, categorising, triage

**Proposal**:
A change Roji suggests that takes effect only when the user accepts it, such as a new area or project. A dismissed proposal does not return in the same form.
_Avoid_: Suggestion, recommendation, prompt

**Engine**:
The part of Roji that decides one thing about a task, such as its filing or its effort, by rules or with a model. Each engine can be swapped on its own.
_Avoid_: AI, model, algorithm, classifier

**Origin**:
Who set a value on a task: the user, an engine, or a named agent. Every value has one.
_Avoid_: Source, author, provenance

**Hand-set**:
A value whose origin is the user, set or corrected by hand. It is final: no engine or agent changes it.
_Avoid_: Manual, override, locked, pinned

### The day

**Today**:
The ordered list of what to work on today, which Roji builds each morning. It stands without approval, and the user changes it by reordering or setting tasks aside.
_Avoid_: Daily plan, agenda, Now list

**Work day**:
A day of the week the user works, with work hours from a set start to a set end. During work hours Today favours work tasks, after them private ones.
_Avoid_: Business day, weekday, shift

**Day off**:
A day of the week the user doesn't work. Work tasks stay out of its Today unless one is due or fixed on that day.
_Avoid_: Weekend, holiday, free day

**Effort**:
Roji's rough guess at how much of the user's own hands-on time a task needs, leaving out anything an agent could prepare. It is a **pebble**, a **rock** or a **boulder**, never minutes.
_Avoid_: Estimate, duration, size, points

**Started**:
A task with any sign of work on it, such as a focus session or a ticked checklist step. Roji favours finishing started tasks over beginning new ones.
_Avoid_: In progress, active, doing

**Not today**:
Taking a task off the current Today only. The next Today may bring it back.
_Avoid_: Snooze, defer, postpone, skip

**Shade**:
How far a task has drifted off the path. A task drifts into the shade while nothing happens to it, and comes back out when there is work on it or something related happens. Today draws from the tasks least in the shade. Shade is never shown, and a task in deep shade is still there.
_Avoid_: Backlog, someday, archive, stale, moss, undergrowth

**Dropped**:
A task the user has decided not to do. Only the user drops a task, and it can always be brought back.
_Avoid_: Deleted, archived, cancelled

### Working on a task

**Focus session**:
One unbroken stretch of the user working on one task in the focus view, from starting it to pausing or leaving. Only one runs at a time.
_Avoid_: Timer, Pomodoro, sprint, time entry

**Footprints**:
The record of what the user worked on and finished, and when: past focus sessions and finished tasks, laid out like a calendar that only looks back.
_Avoid_: Time log, timesheet, logbook, done list, history, trail

### Outside Roji

**Agent**:
An outside program acting for one person through Roji, such as one that prepares a task or hands in tasks it found elsewhere. It sees and changes only what that person can. What an agent changes shows where it came from and can be undone.
_Avoid_: Bot, integration, assistant
