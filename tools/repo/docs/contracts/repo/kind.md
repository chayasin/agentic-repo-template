# Contract: a task kind file

*Status: draft, version 0.2, 2026-12-18, task D-75 (0.1, D-61); 0.2 broke `letter`: see Changes.
Contract 2 of the [Phase 2 plan](../../../../../docs/design/adaptive/contracts.md); the file's purpose:
[registries](../../../../../docs/design/adaptive/registries.md), [tracks](../../../../../docs/design/adaptive/tracks.md). Shared
rules: [README](README.md). Schema: [repo-kind.json](../../../contracts/repo-kind.json).*

A kind says how a task of that kind moves: its name, which starts its tasks' IDs, its branch type,
its steps (each a role and a gate), and the sections its body must hold. One file each, `docs/workflow/kinds/<name>.md`.

| | |
|---|---|
| Written by | Agents propose; a new kind or a change to a kind's steps is Tier 1, and the folder is owner-gated ([self-change](../../../../../docs/design/adaptive/self-change.md)) |
| Read by | `just task` (the ID's word, sections), `just start` (branch type), `just next` (the next step's role), `just lists` (`docs/workflow/kinds/README.md`), the structure check |
| Place | `docs/workflow/kinds/`, a `places` setting; the file name is `<name>.md`; `README.md` there is generated |

## The header

| Field | Type | Required | Meaning |
|---|---|---|---|
| `name` | `kindName`: one lowercase word, 2 to 12 letters or digits; not `msg`, `question`, `req`, `lesson`, `adr` | yes | The kind, as a task's `kind:` names it; equals the file's name. **The word of its tasks' IDs**, `feat-71` ([IDs](ids.md)); every kind shares one count |
| `description` | `description` | yes | When to choose it |
| `branchType` | `name` | no; default the kind's `name` | The `<type>` of `<type>/<id>-<slug>`; replaces `branches.workTypes` |
| `steps` | list of `{role, gate}`, one or more | yes | In order. `role` names a role file; `gate` is `just <recipe>`, a recipe the justfile has. A step is over when its role has run its gate and it passed |
| `sections` | list of headings | no; default `[]` | `##` headings a task of this kind must hold, without the `##`; which tasks are held to it: [task](task.md) |

A gate is a named leaf: a kind orders recipes, never invents one. Arguments come from the task.

## Invalid

The schema refuses (a case each in [repo-kind.cases.tsv](../../../contracts/repo-kind.cases.tsv)):

| Case | Example |
|---|---|
| `letter-field` | `letter: F`: the name is the ID's word (0.2) |
| `reserved-word` | `name: msg`; also `question`, `req`, `lesson`, `adr`: other families' words |
| `name-two-words`, `name-one-letter`, `name-too-long` | `tracer-poc`; `f`; `experimentation` |
| `missing-steps`, `no-steps` | no `steps`; `steps: []` |
| `step-without-role` | `{ gate: just check }` |
| `gate-not-a-recipe` | `cargo test` |
| `section-with-hashes` | `"## Done when"` |
| `paths-field` | `paths: [poc/]`: see below |

The check refuses: `name` not the file's name; two files of one name; a name in the reserved words
setting ([contract 13](../../../../../docs/design/adaptive/contracts.md)) or a milestone's name; a step's role with no
role file; a gate that is not a justfile recipe. A kind removed keeps its tasks' IDs: an ID never changes.

**Decided here: a kind has no `paths`.** The POC's check profile (code-shape checks off in `poc/`)
goes in the settings, by path, beside `exceptions` and `statusExempt`. A check judges files, not tasks:
`just check` on `main` has no task in view, and the task that prunes `poc/<id>/src/` at the verdict, or
a `poc` task that edits a map outside `poc/`, would be judged by the wrong profile. A profile in the kind would hold only while a task of that kind
is open. The settings are owner-gated as the kinds are, so nothing loses its gate.

## The body

`# <name>`, then what the kind is for and one line per step. It may hold brief lines with lesson tags,
as a role does ([role](role.md)); they are given to every agent working a task of this kind.

## Example

Its header is the example [repo-kind.example.json](../../../contracts/repo-kind.example.json).

```markdown
---
name: feat
description: "Builds product code or docs on the standard track: build, review, land."
branchType: feature
steps:
  - { role: builder, gate: just check }
  - { role: reviewer, gate: just review }
  - { role: coordinator, gate: just land }
sections: [Brief]
---
# feat

Today's path. The builder builds in its worktree until `just check` passes; a reviewer that did not
build gives its verdict; the coordinator lands it.
```

## The views

```sql
CREATE VIEW kinds AS
SELECT f.path AS path,
  CAST(MAX(CASE WHEN x.key = 'name' THEN x.value END) AS TEXT) AS name,
  CAST(MAX(CASE WHEN x.key = 'description' THEN x.value END) AS TEXT) AS description,
  CAST(COALESCE(MAX(CASE WHEN x.key = 'branchType' THEN x.value END),
    MAX(CASE WHEN x.key = 'name' THEN x.value END)) AS TEXT) AS branch_type
FROM files f JOIN fields x ON x.path = f.path AND x.idx = -1
WHERE f.kind = 'task-kind'
GROUP BY f.path;

CREATE VIEW kind_steps AS
SELECT k.name AS kind, CAST(x.idx AS INTEGER) AS idx,
  CAST(MAX(CASE WHEN x.key = 'steps.role' THEN x.value END) AS TEXT) AS role,
  CAST(MAX(CASE WHEN x.key = 'steps.gate' THEN x.value END) AS TEXT) AS gate
FROM kinds k JOIN fields x ON x.path = k.path AND x.key IN ('steps.role', 'steps.gate')
GROUP BY k.name, x.idx;

CREATE VIEW kind_sections AS
SELECT k.name AS kind, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS section
FROM kinds k JOIN fields x ON x.path = k.path AND x.key = 'sections';
```

`branch_type` applies the default. Steps are ordered by `idx`; the next step of a task is a query.

## Changes

- 0.1, 2026-12-18, D-61: first draft; `description` added; `paths` left out (decided above); one letter.
- 0.2, 2026-12-18, D-75: **broke** `letter`, removed: the name is the ID's word, one count across kinds
  (the owner, R-20261218-35 to -41, task D-70); `name` narrowed to `kindName`; `kinds.letter` gone.
