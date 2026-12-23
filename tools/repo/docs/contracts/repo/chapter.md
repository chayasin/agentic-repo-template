# Contract: a history chapter

*Status: draft, version 0.3, 2026-12-22, task fix-124 (0.2, 2026-12-19, design-90; 0.1, 2026-12-18, task D-76). Contract 11 of the
[Phase 2 plan](../../../../../docs/design/adaptive/contracts.md); its purpose:
[long-running §4](../../../../../docs/design/adaptive/long-running.md). Shared rules: [README](README.md). Schema:
[repo-chapter.json](../../../contracts/repo-chapter.json).*

A chapter tells one stretch of the project's past in a page: what was built, the decisions taken and
superseded, the lessons kept and dropped, the numbers. Every claim cites an ID. A newcomer reads the
chapters instead of thousands of records; nothing loads them every time.

| | |
|---|---|
| Written by | The retro, at a milestone's close, or every `adapt.chapterDays` for one still open ([settings](settings/README.md)); reviewed like code, the reviewer checking each cited ID |
| Read by | People and newcomers; `just lists` (`docs/history/README.md`, generated); the structure check; the index |
| Place | The `history` place in the settings, `docs/history/`; the file `<nn>-<slug>.md`, `nn` two digits from `01`, one above the last; the folder grows with its first chapter ([seed](../../../../../docs/design/adaptive/seed.md)) |

## The header

| Field | Type | Required | Meaning |
|---|---|---|---|
| `milestone` | a milestone's `id` in the settings: letters, digits, hyphens | yes | The milestone it tells; `M1` today, `phase-2` after D-70 |
| `from`, `to` | `date` | yes | The days it covers; `from` is the day after the last chapter's `to`, or the milestone's first task's `opened` |
| `by` | `taskId` | yes | The retro task that wrote it |
| `ends` | boolean | no; default `false` | `true` when the milestone closed with this chapter: its last |
| `frozen` | list of `path`, each a `.md` | no; default `[]` | The design docs this chapter makes `historical` ([doc status](doc-status.md)) |

The title and the numbers are in the body, never in the header: the header is what a query needs.

## Invalid

The schema refuses (a case each in [repo-chapter.cases.tsv](../../../contracts/repo-chapter.cases.tsv)):

| Case | Example |
|---|---|
| `missing-by` | no `by` |
| `by-free-text` | `by: the retro` |
| `from-not-iso` | `from: 2026/11/30` |
| `frozen-not-md`, `frozen-absolute` | `docs/design/adaptive/`; `/docs/design/adaptive/loop.md` |
| `milestone-with-space` | `milestone: Phase 2` |
| `unknown-field` | `title: The design` |

The check refuses: `nn` not one above the last, or a name not `<nn>-<slug>.md`; `to` before `from`; a
milestone not in the settings; a `by` task that does not exist or is not of the `retro` kind (once kinds
are built); a gap or overlap with the chapter before, for one milestone; a chapter after one whose
`ends` is `true`, for that milestone; a `frozen` path that does not exist, is not under `docs/`, or is a
living doc (an area page, a folder `AGENTS.md`, or under a path in the settings' `adapt.living`, which
names architecture, contracts and conventions here: those are never frozen); a body
section missing or out of order; a list item in a body section with no ID in it.

## The body

`# <nn> — <title>`, then these sections, in order, each a list; every item names at least one ID: a
task, request, ADR, lesson, requirement, or a commit of 7 hex or more.

1. `## Built`: what landed, by goal.
2. `## Decisions`: ADRs accepted and superseded, owner's answers.
3. `## Lessons`: lessons kept and dropped, by ID.
4. `## Numbers`: tasks done, lands, review rounds, days; each with the query or ID it came from.

A chapter has no status line: its header is its state, as a record's is, and the place joins
`statusExempt.noStatus` when the first chapter lands. It is written once; a later correction is a
dated line at the end, never a rewrite.

## Example

Its header is the example [repo-chapter.example.json](../../../contracts/repo-chapter.example.json).

```markdown
---
milestone: M1
from: "2026-11-30"
to: "2027-01-31"
by: retro-140
ends: true
frozen: [docs/design/adaptive/README.md, docs/design/adaptive/loop.md]
---
# 01 — Design

## Built
- Phase 2's contracts, C1 to C5 (D-74), and the tree of goals (D-67).
```

## The index

`just lists` writes `README.md` in the history place while it holds a chapter, and removes it with the last:
a row a chapter in file order, `| Chapter | Title | Milestone | From | To |`; the number links the file, the title
is the body's `# <nn> — <title>`, and a value the header does not give is a dash. One page: `nn` stops at 99.

## The views

```sql
CREATE VIEW chapters AS
WITH c AS (
  SELECT f.path AS path, substr(f.path, length(rtrim(f.path, replace(f.path, '/', ''))) + 1) AS file,
    MAX(CASE WHEN x.key = 'milestone' THEN x.value END) AS milestone,
    MAX(CASE WHEN x.key = 'from' THEN x.value END) AS from_date,
    MAX(CASE WHEN x.key = 'to' THEN x.value END) AS to_date,
    MAX(CASE WHEN x.key = 'by' THEN x.value END) AS by_task,
    MAX(CASE WHEN x.key = 'ends' THEN x.value END) AS ends
  FROM files f JOIN fields x ON x.path = f.path AND x.idx = -1
  WHERE f.kind = 'chapter'
  GROUP BY f.path
)
SELECT CAST(path AS TEXT) AS path, CAST(substr(file, 1, 2) AS INTEGER) AS n,
  CAST(milestone AS TEXT) AS milestone, CAST(from_date AS TEXT) AS from_date,
  CAST(to_date AS TEXT) AS to_date, CAST(by_task AS TEXT) AS by_task,
  CAST(COALESCE(ends = 'true', 0) AS INTEGER) AS ends
FROM c;

CREATE VIEW chapter_frozen AS
SELECT c.path AS chapter, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS path
FROM chapters c JOIN fields x ON x.path = c.path AND x.key = 'frozen';
```

`files.kind = 'chapter'` comes from the `history` place. A boolean is stored as `true` or `false`.
Docs that should be historical and are not: `chapter_frozen` left-joined to `doc_status` on `path`.

## Changes

- 0.1, 2026-12-18, D-76: first draft; `by`, `ends`, `frozen` added to the plan's four fields.
- 0.2, 2026-12-19, design-90: the living docs a chapter never freezes come from `adapt.living`, beside
  area pages and folder `AGENTS.md` files; S-27 built.
- 0.3, 2026-12-22, fix-124: the index's format; `just lists` writes it.
