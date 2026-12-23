# Contract: an area file

*Status: draft, version 0.1, 2026-12-18, task D-61. Contract 3 of the
[Phase 2 plan](../../../../../docs/design/adaptive/contracts.md); the file's purpose:
[long-running §1](../../../../../docs/design/adaptive/long-running.md). Shared rules: [README](README.md). Schema:
[repo-area.json](../../../contracts/repo-area.json).*

An area is a part of the project with an owner: the paths it covers, its docs, its life. One file each,
`docs/areas/<name>.md`. The facts live here; the agent rules for its folder live in that folder's
`AGENTS.md` (contract 15), never here, so no fact has two homes.

| | |
|---|---|
| Written by | Agents, by a task at Tier 1 (the owner accepts, [self-change](../../../../../docs/design/adaptive/self-change.md)); the owner names an owner |
| Read by | `just context` (the task's area: its docs join the role's list); `just lists` (`docs/areas/README.md`, the stale list); the structure check; the retro |
| Place | `docs/areas/`, a `places` setting; the file name is `<name>.md`; `README.md` there is generated |

## The header

| Field | Type | Required | Meaning |
|---|---|---|---|
| `name` | `name` | yes | The area, as a task's or ADR's `area:` names it; equals the file's name |
| `description` | `description` | yes | What it holds, one line |
| `owner` | one line | when `active`; absent when `orphan` | Who answers for it: a person's handle or a role |
| `status` | `active`, `orphan` or `retired` | yes | `orphan`: no owner, its docs on the stale list; `retired`: kept for the IDs that name it, routes no path |
| `paths` | list of `path` | no; default `[]`, a concern | Prefixes it covers; a folder ends with `/` |
| `exclude` | list of `path` | no; needs `paths` | Prefixes under its `paths` that are not its |
| `docs` | list of `path` | no; default `[]` | Added to the reading list of a task in this area |
| `aliases` | list of `name` | no; default `[]` | Its old names, after a rename or merge; a task naming one is in this area |
| `parent` | `name` | no | The area it is part of |

**Which area a path is in.** Of the areas not `retired`, take those with a prefix the path starts with
(a folder prefix) or equals (a file prefix), and drop each that excludes the path; the longest prefix
wins. No match: no area, and code in no area warns, except the
tool's own, under `tools/repo/`. An area with no `paths` is a **concern** (security,
i18n): chosen by task, never by path. Rename or merge: the old name goes to the survivor's `aliases`
and its file goes; retire: the file stays with `status: retired`. No record is rewritten.

## Invalid

The schema refuses (a case each in [repo-area.cases.tsv](../../../contracts/repo-area.cases.tsv)):

| Case | Example |
|---|---|
| `active-without-owner` | `status: active`, no `owner` |
| `orphan-with-owner` | `status: orphan`, `owner: alice` |
| `missing-status`, `unknown-status` | no `status`; `status: archived` |
| `exclude-without-paths` | `exclude` and no `paths` |
| `path-absolute`, `path-glob` | `/packages/billing/`; `packages/*/billing/` |
| `alias-not-kebab` | `Invoicing` |
| `reviewer-field` | `reviewer: opus`: the model lives in the role file only |
| `rules-field` | `rules: [...]`: rules live in the folder's `AGENTS.md` |

The check refuses: `name` not the file's name; a name or alias used twice across areas; two areas not
retired with the same prefix; an `exclude` under none of its own `paths`; a `parent` no area names, or a
cycle of parents; a `docs` path that does not exist.

## The body

`# <name>`, then what the area is in a short paragraph and, if any, its history in dated lines. No
rules for agents and no brief lines: those go to the folder's `AGENTS.md` and to role files.

## Example

Its header is the example [repo-area.example.json](../../../contracts/repo-area.example.json).

```markdown
---
name: billing
description: "Invoices, plans and charges: the billing package and the API routes that serve it."
owner: alice
status: active
paths: [packages/billing/, apps/api/src/billing/]
exclude: [packages/billing/legacy/]
docs: [docs/contracts/billing.md, docs/design/billing.md]
aliases: [invoicing]
parent: commerce
---
# billing

Everything that turns usage into an invoice. 2027-03-02: `invoicing` merged in.
```

## The views

```sql
CREATE VIEW areas AS
SELECT f.path AS path,
  CAST(MAX(CASE WHEN x.key = 'name' THEN x.value END) AS TEXT) AS name,
  CAST(MAX(CASE WHEN x.key = 'description' THEN x.value END) AS TEXT) AS description,
  CAST(MAX(CASE WHEN x.key = 'owner' THEN x.value END) AS TEXT) AS owner,
  CAST(MAX(CASE WHEN x.key = 'status' THEN x.value END) AS TEXT) AS status,
  CAST(MAX(CASE WHEN x.key = 'parent' THEN x.value END) AS TEXT) AS parent
FROM files f JOIN fields x ON x.path = f.path AND x.idx = -1
WHERE f.kind = 'area'
GROUP BY f.path;

CREATE VIEW area_paths AS
SELECT a.name AS area, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS prefix,
  CAST(x.key = 'exclude' AS INTEGER) AS excluded
FROM areas a JOIN fields x ON x.path = a.path AND x.key IN ('paths', 'exclude');

CREATE VIEW area_docs AS
SELECT a.name AS area, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS path
FROM areas a JOIN fields x ON x.path = a.path AND x.key = 'docs';

CREATE VIEW area_names AS
SELECT a.name AS name, a.name AS area FROM areas a
UNION ALL
SELECT CAST(x.value AS TEXT), a.name FROM areas a JOIN fields x ON x.path = a.path AND x.key = 'aliases';

CREATE VIEW file_area AS
WITH hit AS (
  SELECT f.path AS path, p.area AS area, length(p.prefix) AS len
  FROM files f
  JOIN area_paths p ON p.excluded = 0
  JOIN areas a ON a.name = p.area AND a.status <> 'retired'
  WHERE (f.path = p.prefix OR (substr(p.prefix, -1) = '/' AND substr(f.path, 1, length(p.prefix)) = p.prefix))
    AND NOT EXISTS (
      SELECT 1 FROM area_paths e
      WHERE e.area = p.area AND e.excluded = 1
        AND (f.path = e.prefix OR (substr(e.prefix, -1) = '/' AND substr(f.path, 1, length(e.prefix)) = e.prefix)))
)
SELECT h.path AS path, h.area AS area FROM hit h
WHERE h.len = (SELECT MAX(o.len) FROM hit o WHERE o.path = h.path);
```

`file_area` answers "which area is this file in" for every indexed file; a file with no row is in no
area. `area_names` resolves a name or an alias to the area.

## Changes

- 0.1, 2026-12-18, D-61: first draft; `description` added; `owner` tied to `status`.
- 2026-12-22, fix-125: code under `tools/repo/` in no area no longer warns; the header is unchanged.
