# Contract: a folder's AGENTS.md and its one-line CLAUDE.md

*Status: draft, version 0.1, 2026-12-18, task design-69 (`D-69`). Contract 15 of the
[Phase 2 plan](../../../../../docs/design/adaptive/contracts.md); the file's purpose:
[long-running §1](../../../../../docs/design/adaptive/long-running.md). Shared rules: [README](README.md). Schema:
[repo-folder-agents.json](../../../contracts/repo-folder-agents.json).*

An area's agent rules live in an `AGENTS.md` in its folder, as the [AGENTS.md](https://agents.md/)
convention reads; beside it a `CLAUDE.md` of one line, `@AGENTS.md`, since Claude Code loads a
subfolder's `CLAUDE.md` when it reads files there, not its `AGENTS.md`. The area file
([area](area.md)) keeps the facts: owner, paths, docs; this file keeps only the rules. The root
`AGENTS.md` and `CLAUDE.md` are not this format.

| | |
|---|---|
| Written by | Agents, by a task at Tier 1: any line added waits on the owner ([self-change](../../../../../docs/design/adaptive/self-change.md)) |
| Read by | Claude Code (through `CLAUDE.md`), Codex, Cursor, in that folder; `just context`, for a task in its area (B7); the structure check; the stale list (B8) |
| Place | `<folder>/AGENTS.md` and `<folder>/CLAUDE.md`, the folder inside an area's `paths`; both in the folder's map (S-8) |

## The file

No YAML header: every tool loads the file raw. The body:

- `# AGENTS.md — <area>`, as the root's title names its project; `<area>` is the area's `name`.
- Then the **rules**: each a list item `- `, one line, telegraphic ([conventions §8](../../../../../docs/conventions/docs.md));
  nothing else: no paragraph, no heading, no table.
- **No fact another file holds**: no owner, paths, description, docs list, model or command list. A rule
  may link to where a fact lives.
- Every folder `AGENTS.md` above a file applies; the nearest wins where two disagree, and none may
  contradict the root.

What the schema judges is the pair read as one JSON object:

| Field | Type | Required | Meaning |
|---|---|---|---|
| `folder` | `path` ending in `/` | yes | The folder; never the root |
| `area` | `name` | yes | From the title: the area the folder is in |
| `rules` | list of one-line strings, at least one, each at most 300 characters, no repeats | yes | The list items, in order, without `- ` |
| `claude` | exactly `@AGENTS.md` and a newline | yes | The whole of `CLAUDE.md` beside it |

## Invalid

The schema refuses (a case each in [repo-folder-agents.cases.tsv](../../../contracts/repo-folder-agents.cases.tsv)):

| Case | Example |
|---|---|
| `claude-more-than-import` | `CLAUDE.md` also says `Run the tests first.`: a rule only Claude would see |
| `claude-missing` | no `CLAUDE.md` beside it |
| `folder-root`, `folder-without-slash`, `folder-outside-repo` | `""`; `packages/billing`; `../other-repo/billing/` |
| `area-not-kebab` | `# AGENTS.md — Billing` |
| `no-rules` | a title and nothing else |
| `rule-two-lines` | one item over two lines |
| `owner-field` | `owner: alice`: a fact of the area file |

The check refuses: `area` not the area its own path is in (longest prefix, [area](area.md)), so an
`AGENTS.md` in no area or a retired one fails; a `CLAUDE.md` below the root with no `AGENTS.md` beside
it; either file under `human_review/` or a records place; a body line that breaks the rules above. A rule
naming a path or symbol the index no longer finds goes on the stale list (B8). The file counts against
`context.budgetBytes` with the task's area page ([long-running §7](../../../../../docs/design/adaptive/long-running.md)).

## Example

The pair is the example [repo-folder-agents.example.json](../../../contracts/repo-folder-agents.example.json).

`packages/billing/AGENTS.md`:

```markdown
# AGENTS.md — billing

- Money: integer cents, `Cents` type; never float.
- New charge type: contract first, [billing contract](../../docs/contracts/billing.md).
- Tests: `just test billing`; fixtures in `packages/billing/fixtures/`.
```

`packages/billing/CLAUDE.md`:

```markdown
@AGENTS.md
```

## How it lands in the index

`files.kind` is `agents` for every `AGENTS.md` below the root, by name, not by a place. The body is read
into `fields` as a header would be (README): `area` from the title, `idx = -1`; each rule as `rules`,
`idx` from 0. `CLAUDE.md` is indexed as any file.

## The views

```sql
CREATE VIEW folder_agents AS
SELECT CAST(substr(f.path, 1, length(f.path) - 9) AS TEXT) AS folder,
  CAST(f.path AS TEXT) AS path,
  CAST(MAX(CASE WHEN x.key = 'area' THEN x.value END) AS TEXT) AS area,
  CAST(EXISTS (SELECT 1 FROM files c
    WHERE c.path = substr(f.path, 1, length(f.path) - 9) || 'CLAUDE.md') AS INTEGER) AS has_claude
FROM files f LEFT JOIN fields x ON x.path = f.path AND x.idx = -1
WHERE f.kind = 'agents'
GROUP BY f.path;

CREATE VIEW folder_agent_rules AS
SELECT g.folder AS folder, g.area AS area, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS rule
FROM folder_agents g JOIN fields x ON x.path = g.path AND x.key = 'rules';

CREATE VIEW file_agents AS
SELECT f.path AS path, g.path AS agents, g.area AS area,
  CAST(length(g.folder) - length(replace(g.folder, '/', '')) AS INTEGER) AS depth
FROM files f JOIN folder_agents g ON substr(f.path, 1, length(g.folder)) = g.folder;
```

`file_agents` lists, for each file, every folder `AGENTS.md` above it; the highest `depth` is the
nearest. The check's area rule is one query: `folder_agents` joined to `file_area` on `path`, where the
areas differ or `file_area` has no row; `has_claude = 0` is the missing pair.

## Changes

- 0.1, 2026-12-18, design-69: first draft; title names the area; no YAML header; rules only.
