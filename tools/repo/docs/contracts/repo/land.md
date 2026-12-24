# Contract: a land's commit lines

*Status: draft, version 0.2, 2026-12-18, task D-68; 2026-12-19, design-88: built. Contract 9 of the
[Phase 2 plan](../../../../../docs/design/adaptive/contracts.md); their purpose: [the loop](../../../../../docs/design/adaptive/loop.md),
[self-change](../../../../../docs/design/adaptive/self-change.md#undo). Shared rules: [README](README.md). Schema:
[repo-land.json](../../../contracts/repo-land.json).*
*2026-12-24, fix-136: the approval rule states the words test.*

A land is one squash commit on `main` ([workflow §10](../../../../../docs/workflow/branches.md)). Its message holds
lines, `<Label>: <value>`, that say what the land did beyond its diff: the check's warnings, a lesson
added or removed and why, the owner's approval. One revert undoes all of it.

| | |
|---|---|
| Written by | `just land`: the subject, `Task:` and `Check-Warnings:`. The builder, in its commit messages (`just commit`): the rest; the land carries each such line of the branch's commits into the squash, once, in first-seen order |
| Read by | The structure check (`Owner-Approved:`, `Renumber:`, `Tree-Move:`, `Lesson:`); the retro (warnings, lessons, evidence); the lessons list (`added`, `removed`) |
| Place | The message after the subject and a blank line; a line anywhere there counts, as S-10 reads it today |

## The lines

```
<ID> <title>

Task: <ID>
Check-Warnings: none | <rule>=<count>[, <rule>=<count>]*
Lesson: lesson-<n> added|changed|removed       one line each
Evidence: <ref>[, <ref>]*
Retro: <ID>
Owner-Approved: msg-YYYYMMDD-n                  one line each; R-YYYYMMDD-n the alias
Renumber: <path>                                one line each
Tree-Move: <ID>
```

A label starts its line, is spelled as here, and is followed by `: ` and a value; lists are split by `, `.
`Task:`, `Check-Warnings:`, `Evidence:`, `Retro:`, `Tree-Move:` appear at most once.

## The parsed object

| Line | Field | Type | Required | Meaning |
|---|---|---|---|---|
| `Task:` | `task` | `taskId` | yes | The task landed (written today); `D-68` or, after D-70, `design-68` |
| `Check-Warnings:` | `warnings` | integer, 0 or more | yes | The total; `none` is 0. Every land from 0.1 writes it, so 0 differs from "not recorded" |
| | `checkWarnings` | list of `{rule, count}` | when `warnings` > 0, else absent | Each rule that warned in `just check` at the land, with how often; count 1 or more |
| `Lesson:` | `lessons` | list of `{id, action}` | no | `action`: `added`, `changed`, `removed`. Needs `Evidence:` and `Retro:` |
| `Evidence:` | `evidence` | list of `ref`, one or more | no | The hard signals: tasks, requests, review note commits. Task and request IDs in both forms |
| `Retro:` | `retro` | `taskId` | no | The retro whose report proposed this change. Needs `Evidence:` |
| `Owner-Approved:` | `ownerApproved` | list of `requestId`: `msg-YYYYMMDD-n`, or the alias `R-YYYYMMDD-n` | no | The owner's messages that allow an owner-gated change ([request](request.md)) |
| `Renumber:` | `renumber` | list of `path` | no | Each doc whose numbered headings this land renumbers (S-9) |
| `Tree-Move:` | `treeMove` | `taskId` | no | The task whose moves of records this land carries (S-9, today) |

Other labels in the message are not this contract's and are not parsed.

## Invalid

The schema refuses (a case each in [repo-land.cases.tsv](../../../contracts/repo-land.cases.tsv)):

| Case | Example |
|---|---|
| `missing-task`, `missing-warnings` | no `Task:`; no `Check-Warnings:` |
| `warnings-without-rules`, `rules-with-none` | a total with no rules; rules with `none` |
| `warning-count-zero` | `S-4=0` |
| `lesson-without-evidence`, `lesson-without-retro` | `Lesson:` alone |
| `retro-without-evidence` | `Retro:` alone |
| `unknown-action` | `Lesson: lesson-4 moved` |
| `owner-approved-not-a-request`, `request-id-zero` | `Owner-Approved: the owner said yes`; `msg-20261218-0` |
| `renumber-absolute` | `Renumber: /docs/workflow/agents.md` |
| `unknown-line` | a field the contract does not name |

The check refuses, beyond the schema:

- **`Owner-Approved:` verified** (B4): a change to an owner-gated path needs one; each names a request
  on `main`, recorded by the hook, not by hand, dated on or before the commit: one row of
  [request](request.md)'s `requests` view, by `id` or `alias`. Its words are the owner's: a message
  with no words, or with an agent's or system text, is refused
  ([request](request.md#the-section)). The root commit of a fresh copy is exempt: no record exists yet.
- `Task:` names the subject's task; `warnings` is the sum of `checkWarnings`, and a rule is listed once.
- Each `Lesson:` matches a tag the diff adds, edits or removes, and each such tag has its line.
- `Retro:` names a task of the `retro` kind, or a `design` task opened before that kind existed (design-93,
  the first retro). Each `Evidence:` ref exists, a commit reachable from `main`.
- A doc's numbered heading changes number only with its `Renumber:` line, and only that doc.

## Example

The example [repo-land.example.json](../../../contracts/repo-land.example.json) is this
message, parsed:

```
D-91 Builder line: no wall clock in tests

Task: D-91
Check-Warnings: S-4=1, S-17=1
Lesson: lesson-4 added
Lesson: lesson-1 removed
Evidence: B-31, D-50, 3f2a9c1
Retro: D-88
```

## The views

```sql
CREATE VIEW lands AS
SELECT CAST(i.source AS TEXT) AS sha,
  CAST(MAX(i.at) AS TEXT) AS at,
  CAST(MAX(CASE WHEN i.key = 'task' THEN i.value END) AS TEXT) AS task,
  CAST(MAX(CASE WHEN i.key = 'warnings' THEN i.value END) AS INTEGER) AS warnings,
  CAST(MAX(CASE WHEN i.key = 'retro' THEN i.value END) AS TEXT) AS retro,
  CAST(MAX(CASE WHEN i.key = 'treeMove' THEN i.value END) AS TEXT) AS tree_move
FROM items i
WHERE i.kind = 'land' AND i.idx = -1
GROUP BY i.source;

CREATE VIEW land_warnings AS
SELECT CAST(r.source AS TEXT) AS sha, CAST(r.idx AS INTEGER) AS idx, CAST(r.value AS TEXT) AS rule,
  CAST(c.value AS INTEGER) AS count
FROM items r
JOIN items c ON c.kind = 'land' AND c.source = r.source AND c.idx = r.idx AND c.key = 'checkWarnings.count'
WHERE r.kind = 'land' AND r.key = 'checkWarnings.rule';

CREATE VIEW land_lessons AS
SELECT CAST(l.source AS TEXT) AS sha, CAST(l.idx AS INTEGER) AS idx, CAST(l.value AS TEXT) AS lesson,
  CAST(a.value AS TEXT) AS action
FROM items l
JOIN items a ON a.kind = 'land' AND a.source = l.source AND a.idx = l.idx AND a.key = 'lessons.action'
WHERE l.kind = 'land' AND l.key = 'lessons.id';

CREATE VIEW land_refs AS
SELECT CAST(i.source AS TEXT) AS sha,
  CAST(CASE i.key WHEN 'evidence' THEN 'Evidence' WHEN 'ownerApproved' THEN 'Owner-Approved'
    ELSE 'Renumber' END AS TEXT) AS line,
  CAST(i.idx AS INTEGER) AS idx, CAST(i.value AS TEXT) AS value
FROM items i
WHERE i.kind = 'land' AND i.key IN ('evidence', 'ownerApproved', 'renumber');
```

The index parses the first-parent history of `main`; a commit with a `Task:` line is a land.
`just land` counts `Check-Warnings:` by running the structure check on the squashed tree before it
commits: each warning's rule, in the order the check prints them. A land
from before 0.1 has `Task:` only: `warnings` is `NULL` there, not 0.

## Changes

- 0.1, 2026-12-18, D-68: first draft; `Renumber:` names a path, not a task; `Tree-Move:` and `Task:`,
  written today, included; the land carries the builder's lines; request IDs `msg-…`, `R-…` the
  alias ([request](request.md)).
- 0.2, 2026-12-19, design-88: `just land` writes `Check-Warnings:` and carries the builder's lines.
- 2026-12-19, design-86: `Owner-Approved:` verified (S-26, S-10).
- 2026-12-24, fix-132: `Retro:` may name a `design` task opened before the `retro` kind existed.
- 2026-12-24, fix-136: the `Owner-Approved:` rule states the words test (built by fix-133).
