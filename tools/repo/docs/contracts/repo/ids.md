# Contract: a record's ID, and where its file is

*Status: draft, version 0.2, 2026-12-22, task design-127 (0.1, D-75). Part of contracts 6 and 7 of the
[Phase 2 plan](../../../../../docs/design/adaptive/contracts.md); the owner's decision, R-20261218-35 to -42, built by
task D-70. Shared rules: [README](README.md). Schema parts: `kindName`, `taskWordId`, `questionId`,
`reqId`, `adrId` in [repo-common.json](../../../contracts/repo-common.json), beside
`lessonId` and `requestId`.*
*2026-12-19, feat-113: ADRs filed by date confirmed; the owner, msg-20261219-23.*
*2026-12-22, design-127: the template's own ADRs apart and flat, as `tadr`; a project's stay by date; the owner, msg-20261222-23.*

One rule for every family, short enough to state in one line: **an ID is `<word>-<n>`, lower case,
and a record is filed `<place>/YYYY/MM/<id>-<slug>.md` by the day it opened** (the template's `tadr` excepted). The file name holds
what never changes (the date, the ID, the slug); the header holds what changes (kind, milestone,
parent, state). Finding a file is the index's job, `just find`, never a path computed from the ID.

| | |
|---|---|
| Written by | The record commands: `just task`, `ask`, `want`, `adr`, the flush; a lesson's writer ([lesson](lesson.md)). One filing function and one ID parser in `tools/repo` for every family (D-70) |
| Read by | Every tool that names a record: `just find`, `related`, `context`, `progress`, the lists, the structure check, the gate |

## The words

| Family | Word | Example | Old form, read as an alias | Count |
|---|---|---|---|---|
| Task | its kind's `name` ([kind](kind.md)) | `feat-71`, `fix-72`, `goal-74` | `D-71`, `B-n`, `L-n` | **one count across all kinds** |
| Question | `question` | `question-4` | `Q-4` | its own |
| Requirement | `req` | `req-12` | `RQ-12` | its own |
| Lesson | `lesson` | `lesson-4` | `LS-4`, never written ([lesson](lesson.md)) | its own |
| Owner's message | `msg` | `msg-20261218-30` | `R-20261218-30` ([request](request.md)) | per UTC day |
| ADR, the project's | `adr` | `adr-11` | `ADR-0011` | its own |
| ADR, the template's | `tadr` | `tadr-11` | `adr-11`, `ADR-0011` while no `adr-11` exists ([ADR](adr.md)) | its own |

- `n` starts at 1, no leading zeros. The next is one above the highest ever used in its count, old IDs
  included, so a number is never reused: `feat-71` and `fix-71` never both exist.
- **Matching by list.** A tool knows an ID by its word: the family words above and the kinds' names,
  from the kind files. A loose pattern never decides, so `phase-2` or `utf-8` in prose is no ID.
- The family words are reserved: no kind takes one (`kindName`), nor a milestone's name.
- A task's word is its kind on the day it opened. A kind changed later edits `kind:` in the header; the
  ID stays ([task](task.md)).

## Aliases

Only the new form is written. Commits, review notes and request headings keep the old form forever
(S-9; a commit is never rewritten), so every reader takes both:

- **Families whose number carries over**: one map in the settings (contract 13), old word to new:
  `Q` → `question`, `RQ` → `req`, `LS` → `lesson`, `R` → `msg`, `ADR` → `adr`. `ADR-0011` is `adr-11`.
- **Tasks**: the letter does not say the kind (`D-61` may become `docs-61`), and a project with both
  `D-5` and `B-5` has two counts to fold into one. So the move writes the old ID into the task's
  `alias` field ([task](task.md)); a number changes only where two letters collided, and the move lists
  each such task. `just find D-61` reads `alias`; a task opened after the move has none.

## Where the file is

| Family | File | Its day |
|---|---|---|
| Task | `records/tasks/YYYY/MM/<id>-<slug>.md` | `opened` |
| Question | `records/questions/YYYY/MM/<id>-<slug>.md` | `asked` |
| Requirement | `records/requirements/YYYY/MM/<id>-<slug>.md` | its first `## History` line |
| ADR | `docs/adr/YYYY/MM/<id>-<slug>.md`, the owner's word (msg-20261219-23) | `date` ([ADR](adr.md)) |
| Template's ADR | `docs/adr/template/<id>-<slug>.md`, the owner, msg-20261222-23 | none |
| Request, session | as today: `YYYY/MM/<date>-<order>-<slug>.md` | `date` |
| POC | `poc/<task id>-<slug>/README.md`, beside its code ([POC card](poc.md)) | the task's |

- The place is the family's `places` setting; `<slug>` is the title's, at most `filing.maxSlug`
  characters, cut at a word.
- A month holds day folders, `DD/`, from the day its entries (its README too) plus one folder for each
  day left in the month would pass the smaller of `filing.maxEntries` (S-16) and 45 under `filing.pageLines`, so the
  later days never overflow it; files already filed stay, and each day folder has its generated map (D-98, `filing::dated_dir`).
- **A file never moves.** A kind, milestone or area changed is a header edit. `just move` stays the
  one way to move a folder ([folders](../../../../../docs/design/folders.md)).

## Invalid

Each format's schema refuses a bad ID of its own ([task](task.md), [ADR](adr.md),
[kind](kind.md)). The check refuses: an ID not its file name's; a file whose `YYYY/MM` is not its
day's; a task number used twice, in any kind; a new task whose word is not its `kind`; an ID whose
word is not in the list; an `alias` used twice, or equal to another record's ID.

## The view

```sql
CREATE VIEW record_ids AS
SELECT CAST(f.path AS TEXT) AS path, CAST(f.kind AS TEXT) AS family,
  CAST(x.value AS TEXT) AS id,
  CAST(substr(x.value, 1, instr(x.value, '-') - 1) AS TEXT) AS word,
  CAST(substr(x.value, instr(x.value, '-') + 1) AS INTEGER) AS n,
  CAST((SELECT a.value FROM fields a
    WHERE a.path = f.path AND a.key = 'alias' AND a.idx = -1) AS TEXT) AS alias
FROM files f JOIN fields x ON x.path = f.path AND x.key = 'id' AND x.idx = -1
WHERE f.kind IN ('task', 'question', 'requirement', 'adr');
```

`just find <old ID>` is `SELECT path FROM record_ids WHERE id = ?1 OR alias = ?1`, after the settings'
map turns `Q-4` into `question-4`. `n` is the task's number for a task; a request's ID is in its
heading, read by the `requests` view ([request](request.md)). The next task number:
`SELECT COALESCE(MAX(n), 0) + 1 FROM record_ids WHERE family = 'task'`.

## Changes

- 0.1, 2026-12-18, D-75: first draft, the owner's rule (R-20261218-35 to -42) as a format; D-70 builds it.
- 0.2, 2026-12-22, design-127: `tadr`, the template's ADRs, filed flat.
