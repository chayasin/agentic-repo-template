# Contract: a doc's status line, living or historical

*Status: draft, version 0.1, 2026-12-18, task D-76. Contract 10 of the
[Phase 2 plan](../../../../../docs/design/adaptive/contracts.md); its purpose:
[long-running §3, §5](../../../../../docs/design/adaptive/long-running.md). Shared rules: [README](README.md). Schema:
[repo-doc-status.json](../../../contracts/repo-doc-status.json).*

A doc opens with its title and one italic status line ([conventions §8](../../../../../docs/conventions/docs.md)).
Two optional parts join the line's head: whether the doc is **living** (kept current, checked for
staleness) or **historical** (frozen at its milestone), and the day it was last **reviewed** without a
change of meaning. Every status line written so far still parses, unchanged.

| | |
|---|---|
| Written by | Agents, by a task, as any doc: the writer of the doc; the retro sets `historical` when a chapter freezes the doc ([chapter](chapter.md)); a review that changes no meaning sets `reviewed` |
| Read by | The structure check (S-5); the stale list (B8); `just lists`; the index, `files.status` as today and the view below |
| Place | The first italic paragraph after a doc's `# ` title, within its first eight lines; a doc that S-5 exempts (records, a part's "Part of" line, a header file) has none |

## The line

```
*Status: <status>[, <life>][, version <x.y>], <YYYY-MM-DD>[, reviewed <YYYY-MM-DD>]<rest>*
```

- The head is parts split by `, `, in this order; `<rest>` starts with `,`, `.`, `;`, `:` or the
  closing `*`, and is free text: what the doc is for, the task, its links; dated changes, one line per task, follow it ([conventions §8](../../../../../docs/conventions/docs.md)).
- The line may wrap; it ends at the closing `*`. Only the head is parsed; the plan's `reviewed:` is
  written `reviewed <date>`, as `version <x.y>` is.
- A part of a split doc opens with "Part of"; if its line also holds `Status: `, the head is read from
  there, as `flow-profiles.md`'s is. A folder map's `README.md` needs none (S-5); a split doc's has one.
- `living` is the default, so a line without `<life>` is living. `version` is a contract's.

## The parsed object

| Field | Type | Required | Meaning |
|---|---|---|---|
| `status` | lower-case word | yes | One of the `statuses` setting; the doc's kind narrows it (conventions §8) |
| `life` | `living` or `historical` | no; default `living` | Historical: frozen; never checked for staleness, never edited but to fix a link |
| `version` | `<major>.<minor>` | no | A contract's version ([workflow §4](../../../../../docs/workflow/checks-and-done.md)) |
| `date` | `date` | yes | The day of the status, as today |
| `reviewed` | `date` | no; default `date` | The last review that found nothing to change; resets the stale count |

## Invalid

The schema refuses (a case each in [repo-doc-status.cases.tsv](../../../contracts/repo-doc-status.cases.tsv)):

| Case | Example |
|---|---|
| `missing-date` | `*Status: accepted, carried from the template*` |
| `unknown-life` | `frozen` |
| `reviewed-not-iso` | `reviewed March 2027` |
| `version-three-parts` | `version 0.1.0` |
| `status-upper-case` | `Accepted` |
| `unknown-field` | an `owner` part |

The check refuses: a `status` not in the `statuses` setting, or not one the doc's kind allows (S-5);
`reviewed` before `date`; a `historical` doc that no chapter lists in `frozen`, or a doc a chapter
freezes that is not `historical` ([chapter](chapter.md)); a historical doc changed after its chapter
landed, except in its links (S-6 still holds); a commit that changes only `reviewed` and also adds a
dated clause, or a clause added with no change of meaning. `statuses` in the settings never holds
`living`, `historical`, `reviewed` or `version` ([settings](settings/README.md)): the head stays clear.

## Example

The example [repo-doc-status.example.json](../../../contracts/repo-doc-status.example.json)
is this line, parsed; the case `living` in [repo-doc-status.cases.tsv](../../../contracts/repo-doc-status.cases.tsv)
is a line written before 0.1.

```markdown
*Status: accepted, historical, 2026-12-18, reviewed 2027-03-02, task D-60. Frozen by the M1 chapter.*
```

## The view

A status line is a format in a line ([README](README.md)): it lands in `items` with `kind = 'status'`,
`source` the doc, `n` the line the status line starts on, `at` `NULL` (the file is current).

```sql
CREATE VIEW doc_status AS
SELECT CAST(i.source AS TEXT) AS path,
  CAST(i.n AS INTEGER) AS line,
  CAST(MAX(CASE WHEN i.key = 'status' THEN i.value END) AS TEXT) AS status,
  CAST(COALESCE(MAX(CASE WHEN i.key = 'life' THEN i.value END), 'living') AS TEXT) AS life,
  CAST(MAX(CASE WHEN i.key = 'version' THEN i.value END) AS TEXT) AS version,
  CAST(MAX(CASE WHEN i.key = 'date' THEN i.value END) AS TEXT) AS date,
  CAST(COALESCE(MAX(CASE WHEN i.key = 'reviewed' THEN i.value END),
    MAX(CASE WHEN i.key = 'date' THEN i.value END)) AS TEXT) AS reviewed
FROM items i
WHERE i.kind = 'status' AND i.idx = -1
GROUP BY i.source, i.n;
```

The stale list's churn rule, lands since the last review:
`SELECT d.path, COUNT(l.sha) FROM doc_status d JOIN lands l ON date(l.at) > d.reviewed WHERE d.life = 'living' GROUP BY d.path`.
Counting only lands on the doc's area's paths needs each land's changed paths, which the index does
not hold yet; B8 adds them. `files.status` keeps the first word, as today.

## Changes

- 0.1, 2026-12-18, D-76: first draft; `life` and `reviewed` in the head; every existing line parses.
