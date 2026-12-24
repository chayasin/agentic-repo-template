# Conventions: headers

*Part of [Conventions](README.md). The YAML header of each kind of record, read by
[tools/repo](../../tools/repo/README.md) with a YAML library. Links between records use IDs,
not paths, so a move never breaks them; the generated lists turn IDs into links.*

```markdown
---
id: design-3
kind: design
milestone: M1
state: open
title: Sketch the first screens
result: docs/design/screens.md
from: [msg-20261130-4]
blocked_by: []
next: 1
---
# design-3 — Sketch the first screens

What the task needs. When it is done, `just done` sets `state: done` and `done: <date>`, and adds the
result in a line here.
```

**Where a record's file is: `<place>/YYYY/MM/<id>-<slug>.md`, by the day it opened** (a month past the smaller of
`filing.maxEntries` and 45 under `filing.pageLines` holds `DD/` folders), the same for every family and never moved. Find a record with
`just find`, never by computing a path from its ID ([folders](../design/folders.md), [IDs](../../tools/repo/docs/contracts/repo/ids.md)).
**An ID is a word and a number**, `<word>-<n>`, lower case: a task's word is its `kind` (`feat-102`), then `question-4`, `req-12`, `lesson-4`, `msg-20261218-30`, `adr-15`. The old forms (`D-61`, `Q-4`, `RQ-12`, `R-…`, `ADR-0011`) are read as aliases, never written.

| Record | Fields |
|---|---|
| Request | `date`, `order` (the session's number in the day; 0 for a day with no session), `messages` (how many it holds; the next day's `k` comes from the day's counters, never from counting headings). The body is the messages: each a section `## msg-YYYYMMDD-k · HH:MM` (UTC) with its words word for word inside a fenced block longer than any backtick run in them; the file only grows, by whole sections, and `messages` only rises (S-9) |
| Question | `id`, `title`, `state` (open, answered, dropped), `asked`, `answered`. The body has `# question-n — title`, then Now, Choices, Recommendation, and once answered, Answer and Went to; the lists are built from these sections |
| Task | `id` (`feat-102`), `kind` (a kind file's name, the ID's word the day it opened; it may change later, the ID never does), `milestone`, `state` (open, claimed, blocked, done, dropped), `title`, `parent` (the goal task it sits under; optional; [tracking as a tree](#tracking-as-a-tree)), `result` (a path, a list of them, or words such as "an ADR"), `from` (the IDs of what led to it: the owner's messages, `msg-20261130-4`, and tasks of kind `retro`, `retro-3`; optional, `just task … --from <ID>`, repeatable), `blocked_by` (IDs, or `owner`; needed when blocked), `for` (the requirements it serves, `req-12`; optional, `just task … --for req-12`; also `--kind <kind>`, `--parent <ID>` and `--blocked-by <ID>`, repeatable), `undoes` (the tasks it reverses; set by `just drop`), `next` (its place in the board's Next, unique among open tasks; optional), `opened` (the date `just task` made it), `started` (the date the claim, or `just start`, set it; gone when `just abandon` frees it), `done` (the date it was done or dropped), `alias` (its old ID, `D-61`, set by the move so `just find D-61` finds it; never written by `just task`); the three dates are `YYYY-MM-DD`, UTC |
| Requirement | `id` (`req-12`), `title`, `state` (wanted, met, dropped), `area` (its folder). The body has `# req-n — title`, `## Now` (true today, rewritten by each event) and `## History` (append-only lines `- date · msg-YYYYMMDD-k · added, changed, dropped, restored or met · words`; the last one gives the state, S-15) ([requirements](../design/requirements.md)) |
| Session | `date`, `order` (its place in the day; the `<n>` in its file name), `title`. The body has `# date — title`, what happened, and `## Now`, where things stand; the latest one's is the Now of `status.md`, and `just session` carries it into the next |
| ADR | `id` (`adr-15`; its file `docs/adr/YYYY/MM/adr-15-<slug>.md` by `date`; the template's own `tadr-15`, in `docs/adr/template/`), `status`, `date`, `topic` (one of the settings' `adrs.topics`), `summary` (its row in the index), `status_note`, `amends`, `superseded_by`. The title is the `#` heading; the `- **Status:**` line below it must agree with the header (S-5) |
| List | `generated: true` and the command that wrote it; never edited by hand |
| The owner's own | None: they are read only. The index takes their kind from their path |

## Tracking as a tree

Milestone → goal → task → steps. A **goal** is a task of kind `goal`; `parent` names it (`just parent` and `--parent` set the kind; a `retro` task is refused). Its state is its own: `just done` refuses it while a child is open (dropped counts as closed).

| Level | Where | Rule |
|---|---|---|
| Milestone | `tasks.milestones` in the [settings](settings.yaml): `id`, `prefix`, `title`, `list`, optional `due` (`YYYY-MM-DD`) | The forecast of `just progress` is read against `due` |
| Goal | A task with children; `just task <milestone> "<title>" --kind <kind> --parent <ID>` makes a child, `just parent <goal ID> <task ID>...` moves tasks under a goal | A task has one parent; goals nest, a task has at most 3 goals above it; a missing parent or a cycle fails the check (S-5) |
| Task | One file | Counted by its state |
| Steps | A `## Steps` section of the task: `- [ ]` and `- [x]` lines | Counted done of total; no IDs, no files; a step too big to be one line is a task |

`just progress [ID]` answers "how is it going, what is left, the timeline" from these fields and the
dates; agents use it instead of reading task files ([§10](context.md)). A goal's count is its tasks that
are not goals, dropped ones left out; its steps are the steps of its own and of those tasks.

A new field is a row here and a reader in `tools/repo/src/fields`, test first.

*2026-12-19, docs-103: IDs are words and files are by date (tadr-15); this page's examples follow.*
*2026-12-22, design-127: an ADR's `topic`, and the template's own `tadr-n` (tadr-16).*
