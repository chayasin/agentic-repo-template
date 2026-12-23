# Contract: a role file

*Status: draft, version 0.1, 2026-12-18, task D-61. Contract 1 of the
[Phase 2 plan](../../../../../docs/design/adaptive/contracts.md); the file's purpose:
[registries](../../../../../docs/design/adaptive/registries.md). Shared rules: [README](README.md). Schema:
[repo-role.json](../../../contracts/repo-role.json).*

A role is one file, `docs/roles/<name>.md`: the one home of its model, tools, reading list and brief
lines. The roles table in `docs/roles/README.md` and `.claude/agents/<name>.md` are generated from it
(none for a role on `inherit`, see Changes).

| | |
|---|---|
| Written by | Agents, by a task: a role's reading list, description and brief lines are Tier 0; a model downgrade and the review, coordinator and retro roles are Tier 1 ([self-change](../../../../../docs/design/adaptive/self-change.md)) |
| Read by | `just context` (reads, readsWhen, the areas' docs, the brief lines); `just lists` (`docs/roles/README.md`, `.claude/agents/<name>.md`); the structure check; the retro, by the lesson tags |
| Place | `docs/roles/`, a `places` setting; the file name is `<name>.md`; `README.md` there is generated |

## The header

| Field | Type | Required | Meaning |
|---|---|---|---|
| `name` | `name` | yes | The role; equals the file's name |
| `description` | `description` | yes | When to use it; becomes the agent file's `description` |
| `model` | string | yes | One of the `models` setting ([contract 13](../../../../../docs/design/adaptive/contracts.md)), or `inherit`: the session's model, as for the coordinator |
| `tools` | list of tool names | no; absent = every tool the session has | Claude Code tool names, each once: `Read`, `mcp__server__tool`, `Bash(git log:*)`; no commas |
| `reads` | list of `path` | no; default `[]` | Read first, in order |
| `readsWhen` | map: condition → list of `path` | no; default `{}` | Read when the condition holds; a condition is one line, at most 80 characters; each list has one path or more |
| `areas` | list of `name` | no; default `[]`, every area | The areas it works in; `just context` adds their `docs` |

## Invalid

The schema refuses (a case each in [repo-role.cases.tsv](../../../contracts/repo-role.cases.tsv)):

| Case | Example |
|---|---|
| `missing-model` | no `model` |
| `name-not-kebab` | `name: Builder` |
| `tools-not-a-list` | `tools: Read, Edit`, the agent file's form |
| `read-outside-repo` | `../other-repo/AGENTS.md` |
| `read-absolute` | `/etc/passwd` |
| `reads-when-empty` | a condition with no path |
| `unknown-field` | `group: build` |
| `description-two-lines` | a newline in `description` |

The check refuses, as it does a bad record header (S-5, S-6): `name` not the file's name; two files of
one name; `model` neither `inherit` nor in `models`; a `reads` or `readsWhen` path that does not exist;
an area no area file names (by name or alias); a body line that breaks the rules below.

## The body

- `# <name>`, then the role's **brief lines**: each a list item `- `, one rule, plain words; nothing else.
- A line added after a failure ends with its lesson tag, `(lesson-<n>; why: <IDs or commits>; look
  again: YYYY-MM-DD)`, defined by [lesson](lesson.md); a line from before Phase 2 has none.
- The file is always loaded for its role, so it counts against `context.budgetBytes`; S-4 holds.

## Example

Its header is the example [repo-role.example.json](../../../contracts/repo-role.example.json).

```markdown
---
name: builder
description: Builds one task, code or docs, in its own git worktree. Use when a task is ready to build.
model: sonnet
tools: [Read, Edit, Write, Bash, Grep, Glob]
reads: [docs/workflow/agents.md, docs/design/code-structure.md, docs/conventions/code.md, docs/conventions/simple-code.md]
readsWhen: { "a contract changes": [docs/workflow/checks-and-done.md] }
areas: []
---
# builder

- Work in your worktree: `just start`, `just commit`; never land, never push.
- Stream a large file, never load one whole: the machine is shared. (lesson-2; why: D-52; look again: 2027-06-18)
```

## The views

```sql
CREATE VIEW roles AS
SELECT f.path AS path,
  CAST(MAX(CASE WHEN x.key = 'name' THEN x.value END) AS TEXT) AS name,
  CAST(MAX(CASE WHEN x.key = 'description' THEN x.value END) AS TEXT) AS description,
  CAST(MAX(CASE WHEN x.key = 'model' THEN x.value END) AS TEXT) AS model
FROM files f JOIN fields x ON x.path = f.path AND x.idx = -1
WHERE f.kind = 'role'
GROUP BY f.path;

CREATE VIEW role_tools AS
SELECT r.name AS role, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS tool
FROM roles r JOIN fields x ON x.path = r.path AND x.key = 'tools';

CREATE VIEW role_reads AS
SELECT role, CAST(condition AS TEXT) AS condition, CAST(idx AS INTEGER) AS idx, CAST(path AS TEXT) AS path
FROM (
  SELECT r.name AS role, NULL AS condition, x.idx AS idx, x.value AS path
  FROM roles r JOIN fields x ON x.path = r.path AND x.key = 'reads'
  UNION ALL
  SELECT r.name, substr(x.key, 11), x.idx, x.value
  FROM roles r JOIN fields x ON x.path = r.path AND substr(x.key, 1, 10) = 'readsWhen.'
);

CREATE VIEW role_areas AS
SELECT r.name AS role, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS area
FROM roles r JOIN fields x ON x.path = r.path AND x.key = 'areas';
```

`role_reads.condition` is `NULL` for `reads`; a role with no `tools` has no `role_tools` rows, and
means every tool.

## Changes

- 0.1, 2026-12-18, D-61: first draft, from the plan's fields; `description` one line; `inherit` allowed.
- 0.1, 2026-12-18, D-68: the lesson tag's ID is `lesson-<n>` (R-20261218-35); a body rule, no field changed.
- 0.1, 2026-12-19, design-84: a role whose `model` is `inherit` gets no `.claude/agents/` file: it is the
  session itself, and a coordinator subagent would invite a subagent land (tadr-10). No field changed.
