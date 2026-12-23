# Contract: a lesson tag

*Status: draft, version 0.2, 2026-12-18, task D-68; 2026-12-19, design-88: built. Contract 5 of the
[Phase 2 plan](../../../../../docs/design/adaptive/contracts.md); the tag's purpose: [the loop](../../../../../docs/design/adaptive/loop.md#lessons-as-items).
Shared rules: [README](README.md). Schema: [repo-lesson.json](../../../contracts/repo-lesson.json).*

A lesson is one brief line in a role or kind file, learned from a failure, with a tag at its end: its
ID, the evidence, and the day to judge it again. No record kind and no command: the index reads the tags,
and `just lists` gathers them into the lessons list.

| | |
|---|---|
| Written by | The builder of a retro's proposal (Tier 0, [self-change](../../../../../docs/design/adaptive/self-change.md)); never the retro itself. The land that adds, changes or removes one carries a `Lesson:` line ([land](land.md)) |
| Read by | The retro (counts, due dates), `just lists` (the lessons list: `recurred`, `cited`, past due), the structure check; every agent of the role, as a brief line |
| Place | The body of a [role](role.md) or [kind](kind.md) file, a list item; one tag a line |

## The line

```
- <text> (lesson-<n>; why: <ref>[, <ref>]*; look again: YYYY-MM-DD)
```

- One space before `(`; the tag ends the line. Parts are split by `; `, refs by `, `, exactly.
- `lesson-<n>` is lower case (R-20261218-35); the letter form `LS-<n>` is refused.
- A `ref` is a task ID, a request ID (`msg-YYYYMMDD-n`, or the alias `R-YYYYMMDD-n`, [request](request.md)),
  or a commit (a review note's commit: notes sit on commits).
  **Task IDs in both forms** until D-70 renames them: `D-50` and `design-50` are both accepted.

## The parsed object

| Field | Type | Required | Meaning |
|---|---|---|---|
| `id` | `lessonId`, `lesson-<n>`, n from 1 | yes | The lesson; unique across every role and kind file |
| `text` | one line, at most 300 characters, no second tag | yes | The rule, without `- ` and without the tag |
| `why` | list of `ref`, one or more, each once | yes | The hard signals it came from ([loop](../../../../../docs/design/adaptive/loop.md#hard-signals-only)) |
| `lookAgain` | `date` | yes | The day the retro judges it: kept, or removed if never cited and never recurred |

No defaults: a tag with a part missing does not parse.

## Invalid

The schema refuses (a case each in [repo-lesson.cases.tsv](../../../contracts/repo-lesson.cases.tsv)):

| Case | Example |
|---|---|
| `missing-look-again` | no `look again:` part |
| `no-why` | `why:` with no ref |
| `why-free-text` | `why: the build broke twice` |
| `date-not-iso` | `look again: 31/03/2027` |
| `id-a-letter`, `id-upper-case` | `LS-4`; `Lesson-4` |
| `two-tags` | a second `(lesson-…)` in the text |
| `text-two-lines` | a newline in the text |

The check refuses: one ID on two lines, in one file or two; an ID a land's `Lesson: lesson-<n> removed`
line already named (IDs are never reused); a new ID not one above the highest ever used; a tag outside a
role or kind file's brief lines; a task or request in `why` that does not exist; a commit in `why` that
`main` cannot reach. Past `lookAgain` is not invalid: the lessons list shows it as due.

## Example

The example [repo-lesson.example.json](../../../contracts/repo-lesson.example.json)
is this line, parsed:

```markdown
- A test reads no wall clock or run date. (lesson-4; why: B-31, design-50; look again: 2027-03-31)
```

## The views

```sql
CREATE VIEW lessons AS
SELECT CAST(MAX(CASE WHEN i.key = 'id' THEN i.value END) AS TEXT) AS id,
  CAST(i.source AS TEXT) AS path,
  CAST(i.n AS INTEGER) AS line,
  CAST(MAX(CASE WHEN i.key = 'text' THEN i.value END) AS TEXT) AS text,
  CAST(MAX(CASE WHEN i.key = 'lookAgain' THEN i.value END) AS TEXT) AS look_again
FROM items i
WHERE i.kind = 'lesson' AND i.idx = -1
GROUP BY i.source, i.n;

CREATE VIEW lesson_why AS
SELECT l.id AS lesson, CAST(i.idx AS INTEGER) AS idx, CAST(i.value AS TEXT) AS ref
FROM lessons l
JOIN items i ON i.kind = 'lesson' AND i.source = l.path AND i.n = l.line AND i.key = 'why';

CREATE VIEW lesson_counts AS
WITH named AS (
  SELECT l.id AS id, r.verdict AS verdict, r.at AS at
  FROM lessons l JOIN review_notes r ON (r.notes || ' ') GLOB '*' || l.id || '[^0-9]*'
),
added AS (
  SELECT x.lesson AS id, MIN(a.at) AS at
  FROM land_lessons x JOIN lands a ON a.sha = x.sha
  WHERE x.action = 'added'
  GROUP BY x.lesson
)
SELECT l.id AS lesson, l.path AS path, l.look_again AS look_again, CAST(d.at AS TEXT) AS added,
  CAST((SELECT COUNT(*) FROM named n WHERE n.id = l.id) AS INTEGER) AS cited,
  CAST((SELECT COUNT(*) FROM named n WHERE n.id = l.id AND n.verdict = 'changes'
    AND n.at > COALESCE(d.at, '')) AS INTEGER) AS recurred
FROM lessons l LEFT JOIN added d ON d.id = l.id;
```

`path` is the role or kind file; its role is `roles.name` where `roles.path = lessons.path`. Due
lessons: `SELECT * FROM lessons WHERE look_again <= date('now')`. `lesson_counts` gives the counts
from history: `cited`, the review notes that name the ID; `recurred`, the `changes` notes that name it
after `added`, the land whose `Lesson:` line added it. `just lists` writes the lessons from the files;
the counts are `just sql` only, since notes are not in every clone and change with every review.

## Changes

- 0.1, 2026-12-18, D-68: first draft; IDs `lesson-<n>` (R-20261218-35); both task ID forms in `why`.
- 0.2, 2026-12-19, design-88: the view `lesson_counts`; the counts are read by `just sql`, the list
  in `docs/roles/README.md` written from the files.
