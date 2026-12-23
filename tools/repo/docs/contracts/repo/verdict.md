# Contract: a review verdict line

*Status: draft, version 0.2, 2026-12-18, task D-68; 2026-12-19, design-88: built. Contract 8 of the
[Phase 2 plan](../../../../../docs/design/adaptive/contracts.md); its purpose: [the loop](../../../../../docs/design/adaptive/loop.md#hard-signals-only).
Shared rules: [README](README.md). Schema: [repo-verdict.json](../../../contracts/repo-verdict.json).*

A review's verdict is a git note on the reviewed commit, `refs/notes/review` ([workflow §9](../../../../../docs/workflow/code-review.md)).
Its first line, the verdict line, becomes structured, so the retro counts rounds and findings with a
query and reads the notes only for themes.

| | |
|---|---|
| Written by | `just review <ID> approve\|changes "<notes>"`, from its arguments and the findings' weights; `just reapprove` and the land's rebase, when they copy an approval to a new commit (they add `carried-from`). Never by hand |
| Read by | `just land` (approved or not: the first word), the retro (rounds, must and should counts), `just lists` (the lessons list's `cited`, from the notes' text), the index |
| Place | Line 1 of a note on `refs/notes/review`; the reviewer's notes follow from line 2, free text |

## The line

```
<verdict> task=<ID> round=<n> must=<n> should=<n>[ carried-from=<commit>]
```

Words split by one space; the keys in this order, each once; nothing else on the line.

## The parsed object

| Field | Type | Required | Meaning |
|---|---|---|---|
| `verdict` | `approve` or `changes` | yes | The first word; `just land` needs `approve` |
| `task` | `taskId` | yes | The task reviewed; the note outlives its branch, so it names it. `D-68` or, after D-70, `design-68` |
| `round` | integer, 1 or more | yes | This review's place among the task's reviews: 1, then 2 after a `changes`. No upper bound here |
| `must` | integer, 0 or more | yes | Must-fix findings ([workflow §9](../../../../../docs/workflow/code-review.md#a-finding)) |
| `should` | integer, 0 or more | yes | Should-fix findings; notes are not counted |
| `carried-from` | `commit`, full | no; absent = a review | The commit whose approval this copies; the line is otherwise the same as that one's |

**Rounds and the flow profile.** D-66 makes review one per task by default and sets, by `flow.profile`,
how many rounds a task may take. That limit is a setting: `just review` refuses a round past it and
the retro reads it. The schema keeps `round` a positive integer, so a profile can change without a
new version of this contract.

## Invalid

The schema refuses (a case each in [repo-verdict.cases.tsv](../../../contracts/repo-verdict.cases.tsv)):

| Case | Example |
|---|---|
| `bare-verdict` | `approve` alone, the form before 0.1 |
| `missing-task` | no `task=` |
| `unknown-verdict` | `reject` |
| `round-zero`, `count-negative` | `round=0`; `must=-1` |
| `approve-with-must` | `approve … must=1`: a must-fix blocks approval |
| `changes-without-findings` | `changes … must=0 should=0` |
| `carried-changes` | `changes … carried-from=…`: only approvals are carried |
| `carried-short-sha` | `carried-from=05ec17e` |
| `unknown-field` | `notes=2` |

The tool refuses, beyond the schema: `task` not the branch's task; `round` not one more than the
task's last uncarried verdict; a `changes` whose `round` is past the profile's limit (an `approve`
past it is written, so a task's last fix can land; design-88 review). A carried line keeps its source's
`round`, `must` and `should`.

**Notes from before 0.1** have a bare first line. The index keeps them with `verdict` only, the rest
`NULL`; they are history, never rewritten.

## Example

The example [repo-verdict.example.json](../../../contracts/repo-verdict.example.json)
is this note's first line, parsed:

```
changes task=D-68 round=1 must=3 should=2
Three must-fix: (1) land.md: Renumber names no path; …
```

## The views

```sql
CREATE VIEW reviews AS
SELECT CAST(i.source AS TEXT) AS sha,
  CAST(MAX(i.at) AS TEXT) AS at,
  CAST(MAX(CASE WHEN i.key = 'task' THEN i.value END) AS TEXT) AS task,
  CAST(MAX(CASE WHEN i.key = 'verdict' THEN i.value END) AS TEXT) AS verdict,
  CAST(MAX(CASE WHEN i.key = 'round' THEN i.value END) AS INTEGER) AS round,
  CAST(MAX(CASE WHEN i.key = 'must' THEN i.value END) AS INTEGER) AS must,
  CAST(MAX(CASE WHEN i.key = 'should' THEN i.value END) AS INTEGER) AS should,
  CAST(MAX(CASE WHEN i.key = 'carried-from' THEN i.value END) AS TEXT) AS carried_from
FROM items i
WHERE i.kind = 'verdict' AND i.idx = -1
GROUP BY i.source;

CREATE VIEW task_reviews AS
SELECT task,
  CAST(COUNT(*) AS INTEGER) AS rounds,
  CAST(SUM(verdict = 'changes') AS INTEGER) AS changes,
  CAST(SUM(must) AS INTEGER) AS must,
  CAST(SUM(should) AS INTEGER) AS should
FROM reviews
WHERE carried_from IS NULL AND task IS NOT NULL
GROUP BY task;

CREATE VIEW review_notes AS
SELECT r.sha AS sha, r.at AS at, r.task AS task, r.verdict AS verdict, CAST(i.value AS TEXT) AS notes
FROM reviews r
JOIN items i ON i.kind = 'verdict' AND i.source = r.sha AND i.key = 'notes' AND i.idx = -1;
```

`sha` is the reviewed commit; `at` the time the note was written. `task_reviews` counts reviews, not
copies: a carried approval is the same review on a new commit. `review_notes` holds each note's text
after line 1 (the item `notes`), for the retro's reading and the lessons' `cited`.

## Counting findings

`just review` counts the findings in its notes: a line `MUST FIX` or `SHOULD FIX` (any case, a colon
allowed; `NOTE` ends a list) opens a list, and each item under it at the line's start (`1.`, `1)`,
`(1)`, `-`, `*`) is one finding. A reviewer writes notes in that shape; nothing else is counted.

## Changes

- 0.1, 2026-12-18, D-68: first draft; `task=` added to the plan's line, since the note outlives its
  branch; `round` without a maximum, for D-66's profile.
- 0.2, 2026-12-19, design-88: the view `review_notes`; how `just review` counts findings; the tool
  writes the line, `just land` reads the first word.
