# Conventions: headers

*Part of [Conventions](README.md). The YAML header of each kind of record, read by
[tools/repo](../../tools/repo/README.md) with a YAML library. Links between records use IDs,
not paths, so a move never breaks them; the generated lists turn IDs into links.*

```markdown
---
id: D-3
milestone: M1
state: open
title: Sketch the first screens
result: docs/design/screens.md
from: [2026-11-30-first-screens]
blocked_by: []
next: 1
---
# D-3 — Sketch the first screens

What the task needs. When it is done, `just done` sets `state: done` and `done: <date>`, and adds the
result in a line here.
```

**Where a record's file is.** A task is `records/tasks/<letter>/<thousands>/<hundreds>/<id>-<slug>.md`
(`d/0-999/0-99/d-3-…`, `b/1000-1999/1200-1299/b-1234-…`); a question is
`records/questions/<thousands>/<hundreds>/q-<n>-<slug>.md`. The path follows from the ID alone and never
changes, so a task's letter stays its first milestone's even when its `milestone` changes
([ADR-0009](../adr/0009-tasks-and-questions-are-filed-by-their-id.md)); the ranges' sizes are the
`filing` settings. People read the generated lists, not these folders ([folders](../design/folders.md)).

| Record | Fields |
|---|---|
| Request | `date`, `order` (the session's number in the day; 0 for a day with no session), `messages` (how many it holds; the next day's `k` comes from the day's counters, never from counting headings). The body is the messages: each a section `## R-YYYYMMDD-k · HH:MM` (UTC) with its words word for word inside a fenced block longer than any backtick run in them; the file only grows, by whole sections, and `messages` only rises (S-9) |
| Question | `id`, `title`, `state` (open, answered, dropped), `asked`, `answered`. The body has `# Q-n — title`, then Now, Choices, Recommendation, and once answered, Answer and Went to; the lists are built from these sections |
| Task | `id`, `milestone`, `state` (open, claimed, blocked, done, dropped), `title`, `group` (the heading it is listed under in its milestone's list; optional), `result` (a path, a list of them, or words such as "an ADR"), `from` (the IDs of the owner's messages that led to it, `R-20261130-4`), `blocked_by` (IDs, or `owner`; needed when blocked), `for` (the requirements it serves, `RQ-12`; optional, `just task … --for RQ-12`; also `--group <name>` and `--blocked-by <ID>`, repeatable), `undoes` (the tasks it reverses; set by `just drop`), `next` (its place in the board's Next, unique among open tasks; optional), `done` (the date it was done or dropped) |
| Requirement | `id` (`RQ-12`), `title`, `state` (wanted, met, dropped), `area` (its folder). The body has `# RQ-n — title`, `## Now` (true today, rewritten by each event) and `## History` (append-only lines `- date · R-YYYYMMDD-k · added, changed, dropped, restored or met · words`; the last one gives the state, S-15) ([requirements](../design/requirements.md)) |
| Session | `date`, `order` (its place in the day; the `<n>` in its file name), `title`. The body has `# date — title`, what happened, and `## Now`, where things stand; the latest one's is the Now of `status.md`, and `just session` carries it into the next |
| ADR | `id`, `status`, `date`, `summary` (its row in the index), `status_note`, `amends`, `superseded_by`. The title is the `#` heading; the `- **Status:**` line below it must agree with the header (S-5) |
| List | `generated: true` and the command that wrote it; never edited by hand |
| The owner's own | None: they are read only. The index takes their kind from their path |

A new field is a row here and a reader in `tools/repo/src/fields`, test first.
