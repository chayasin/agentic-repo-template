# Contract: a task file

*Status: draft, version 0.1, 2026-12-18, task D-75. Contract 6 of the
[Phase 2 plan](../../../../../docs/design/adaptive/contracts.md); today's fields: [headers](../../../../../docs/conventions/headers.md)
(D-67's tree); the ID and the place: [IDs](ids.md). Shared rules: [README](README.md). Schema:
[repo-task.json](../../../contracts/repo-task.json).*

A task is one file. Its name holds what never changes: the day it opened, its ID, its slug. Its header
holds what changes: kind, milestone, parent, area, state, dates. The board, the milestone lists, the day
lists, `docs/status.md` and `just progress` are built from the headers; no file tracks tasks centrally.

| | |
|---|---|
| Written by | `just task` (every field at opening), the claim and `just start` (`started`), `just done`, `just parent`, `just drop` (`undoes`), `just abandon`; on `main` only. `## Brief`: the coordinator, before the agent starts (below). `alias`: the move of D-70 only |
| Read by | Every task command, `just next`, `just progress`, `just lists`, `just context`; the structure check (S-5, S-6); the retro (kind, `## Brief`, follow-ups) |
| Place | `records/tasks/YYYY/MM/<id>-<slug>.md`, by `opened` ([IDs](ids.md)) |

## The header

| Field | Type | Required | Meaning |
|---|---|---|---|
| `id` | `taskWordId`: `<kind>-<n>` | yes | One count across kinds ([IDs](ids.md)); equals the file name's |
| `kind` | `kindName` | yes | A kind file's name: its steps, branch type, sections ([kind](kind.md)). The ID's word on the day it opened; may change later, the ID never does |
| `milestone` | a milestone's `id` in `tasks.milestones` | yes | `M1`, `phase-2`: a name, a header field only |
| `state` | `name`, one of `tasks.states` | yes | `open`, `claimed`, `blocked`, `done`, `dropped`, or a state `like` one (contract 13) |
| `title` | `description` | yes | One line; the `#` heading repeats it |
| `parent` | `taskWordId` | no | The goal it sits under (D-67): one parent, at most 3 goals above it |
| `area` | `name` | no; absent: no area | An area's name or alias ([area](area.md)); `just context` adds its docs (B7); written by hand in the header, `just task` has no flag for it (2026-12-23, docs-128) |
| `result` | `""`, one line, or a list of lines | no; default `""` | A path, paths, or words such as "an ADR" |
| `from` | list of `msg-YYYYMMDD-n` and `retro-n` | no; default `[]` | The owner's messages, and the tasks of kind `retro`, that led to it; set by `just task --from`, repeatable. `R-…` stays only in a header not yet moved; the move writes `msg-…`. An ID given twice is written once |
| `blocked_by` | list of `taskWordId`, `questionId`, `owner` | no; default `[]`; one or more when `blocked` | What it waits on |
| `for` | list of `reqId` | no | The requirements it serves |
| `undoes` | list of `taskWordId` | no | The tasks it reverses; set by `just drop` |
| `next` | integer, 1 or more | no | Its place in the board's Next; unique among open tasks |
| `opened` | `date` | yes | The day `just task` made it; its file's folder |
| `started` | `date` | when `claimed` | Set by the claim or `just start`; gone when `just abandon` frees it |
| `done` | `date` | when `done` or `dropped`; else absent | The day it closed |
| `alias` | an old ID, `D-61` | no | Its ID before D-70's move, so `just find D-61` finds it; never written by `just task` |

A state's rules key on the five base states; a project's own state takes the rules of the one it is
`like` (contract 13), which the check applies.

## The body

- `# <id> — <title>` (S-5), then what it needs, in prose.
- **`## Steps`** (D-67): `- [ ]` and `- [x]` lines only; no IDs. A step too big for a line is a task.
- **`## Brief`**: the brief the coordinator gave the agent that builds it, word for word, in its four
  parts ([conventions §10](../../../../../docs/conventions/context.md#a-tasks-prompt)): role, task, files, limits.
  Written on `main` before the agent starts, by a record command B6 builds; a later round's brief is
  added below, under `### Round <n>`, never rewritten. The retro reads it beside the review notes.
- **`## Follow-ups`**: one list item per follow-up a review named, ending ` → <task ID>` or
  ` → dropped`. A review note writes its follow-ups the same way, after its verdict line
  ([verdict](verdict.md)).
- The `sections` of its kind ([kind](kind.md)) are required once it has `started`, so an open task
  may wait for its brief; a task opened before `tasks.sectionsFrom` ([settings](settings/today.md)) is
  held to none, and none is while it is unset (the owner, msg-20261219-23: new tasks only).

## Invalid

The schema refuses (a case each in [repo-task.cases.tsv](../../../contracts/repo-task.cases.tsv)). `repo check`
runs it over its example and cases, never over a task file: there only the rules under the table are refused.

| Case | Example |
|---|---|
| `id-a-letter`, `id-reserved-word`, `id-zero` | `D-71`; `question-71`; `feat-0` |
| `missing-kind`, `kind-two-words` | no `kind`; `kind: tracer-poc` |
| `parent-a-letter`, `alias-a-word` | `parent: D-74`: written in the new form; `alias: design-61` |
| `blocked-without-blocker`, `blocked-by-request` | `blocked`, `blocked_by: []`; `blocked_by: [msg-…]` |
| `done-without-date`, `open-with-done-date` | `done` with no `done:`; `open` with one |
| `claimed-without-started` | `claimed`, no `started` |
| `from-not-a-message`, `from-old-form`, `from-another-kind` | `from: [design-61]`; `from: [R-20261218-40]`; `from: [feat-3]` |
| `date-not-iso`, `next-zero` | `opened: 18/12/2026`; `next: 0` |
| `title-two-lines`, `unknown-field` | a newline in `title`; `priority: high` |

The check refuses, beside [IDs](ids.md): a `kind` with no kind file; a milestone not in the settings; a
state not in `tasks.states`; a value in `from` that is neither an owner's message on record (`msg-`, or the old
`R-`) nor a `retro` task's ID (on a task with an `alias`, the old `<date>-continue-<n>` passes too); a `parent`, `blocked_by`, `undoes` that is no task (or question); a parent
cycle, or more than 3 goals above (S-5, today); a task named as a `parent` whose kind is not `goal`; an
`area` no area file names; `next` shared; the `#` heading not `<id> — <title>`; its kind's section
missing; a `## Follow-ups` item that does not end in a task ID or `dropped`.

**Decided in D-99: goals.** A parent's kind is `goal`. `just parent <ID> …` and `just task --parent <ID>`
on a task of another kind set its `kind` to `goal` (an old task with no `kind` gains it); the ID stays. A
`retro` task is refused as a parent, nothing written: its kind is what `from` names (2026-12-24, fix-140).
[Headers](../../../../../docs/conventions/headers.md#tracking-as-a-tree) (D-67) is amended by D-100.

## Example

Its header is the example [repo-task.example.json](../../../contracts/repo-task.example.json);
a task after the move, the case `moved` in [repo-task.cases.tsv](../../../contracts/repo-task.cases.tsv).
Its file is `records/tasks/2026/12/feat-71-an-export-button-on-the-report.md`:

```markdown
---
id: feat-71
kind: feat
milestone: phase-2
state: claimed
title: An export button on the report
parent: goal-70
area: billing
result: ""
from: [msg-20261218-40, retro-30]
blocked_by: []
for: [req-12]
opened: 2026-12-18
started: 2026-12-19
---
# feat-71 — An export button on the report

## Steps

- [x] The button, behind no flag
- [ ] The CSV matches the report's rows

## Brief

Role: builder. Task: feat-71, done when the CSV matches the report. Files: … Limits: …
```

The views follow in [task-views.md](task-views.md).

## Changes

- 0.1, 2026-12-18, D-75: first draft. Today's fields (D-67) as they are; `kind` required, with no
  default (the plan said `feature`): the ID carries it (R-20261218-39 to -41); `area`, `alias`,
  `## Brief`, `## Follow-ups` added; header IDs in the new form only.
- 0.1, 2026-12-24, fix-137: `from` also takes a `retro` task's ID; `just task --from` sets it (question-10, msg-20261224-21).
- 0.1, 2026-12-24, fix-140: S-5 holds each `from`; a `retro` task is no goal; no field changed.
- 0.1, 2026-12-19, design-85: the kind's sections from `tasks.sectionsFrom` by `opened`; no field changed.
