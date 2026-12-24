# Contract: a template migration

*Status: draft, version 0.1, 2026-12-18, task D-76. Contract 12 of the
[Phase 2 plan](../../../../../docs/design/adaptive/contracts.md); its purpose:
[long-running §6](../../../../../docs/design/adaptive/long-running.md). Shared rules: [README](README.md). Schema:
[repo-migration.json](../../../contracts/repo-migration.json).*

A migration takes a project from one template release to the next: the steps an agent follows, as
Nx's prompt migrations do, and the gates it runs after. An `upgrade` task applies **one version at a
time**, a commit per migration. Migrations live in the template's repo only, never in a fresh copy
([seed](../../../../../docs/design/adaptive/seed.md)); a project reads them from the template's tag.
2026-12-24, docs-141: the public repo is the template's repo, so a copy GitHub makes of it does carry
`docs/migrations/`; the project may delete the folder.

| | |
|---|---|
| Written by | The template's maintainers, with the release that needs it, in the release's task; reviewed like code |
| Read by | The `upgrade` kind's builder; `just check`'s "template behind" warning (B8), by `template.version` in the project's settings; the index |
| Place | The `migrations` place in the settings, `docs/migrations/`; the file `<version>.md`, the version the release is tagged with, without its `v` |

## The header

| Field | Type | Required | Meaning |
|---|---|---|---|
| `version` | `X.Y.Z`, no leading zeros | yes | The release it upgrades to; equals the file's name and the tag `vX.Y.Z` |
| `from` | `X.Y.Z` | yes | The release before it; the migration applies only to a project at `from` |
| `released` | `date` | yes | The tag's day |
| `files` | list of `path` | no; default `[]` | The core files the release changed, merged three-way (base, project, new); each under the settings' `core.paths` |
| `after` | list of `just <recipe> [args]`, one or more, holding `just check` | yes | Run in order after the steps; the upgrade lands only when all pass |

**Decided here: a version has three parts.** The tags are `vX.Y.Z` ([workflow §10](../../../../../docs/workflow/branches.md));
a migration per tag keeps the walk one step at a time with no gaps. A release that needs no step still
has its migration, with `files` and an empty `## Steps`. The build plan's `0.2.md` is `0.2.0.md`.

## Invalid

The schema refuses (a case each in [repo-migration.cases.tsv](../../../contracts/repo-migration.cases.tsv)):

| Case | Example |
|---|---|
| `version-two-parts` | `version: "0.2"` |
| `missing-from`, `missing-released` | no `from`; no `released` |
| `after-without-check` | `after: [just lists]` |
| `after-not-a-recipe` | `cargo test` |
| `steps-field` | `steps:` in the header: steps are the body |

The check refuses (in the template's repo): `version` not the file's name; two migrations from one
`from`; a `from` that is not the previous release's `version`; a recipe in `after` the justfile lacks;
a `files` path outside `core.paths`, or one that does not exist at the tag; `released` not the tag's day.

## The body

`# Migration to <version>`, then:

1. `## What changed`: for the owner, in plain words; links to the ADRs and tasks.
2. `## Steps`: a numbered list, each item one thing an agent does, in order: a settings key to add with
   its value or its rule, a file to move, a command to run. A step never rewrites a record, never
   touches `human_review/`, and names every path it writes; a core file the project deleted stays deleted.

The upgrade's own rules, from [long-running §6](../../../../../docs/design/adaptive/long-running.md): the three-way
merge of each file in `files`; `just check` refuses conflict markers and `.rej` files; after the
commit, `template.version`, `commit` and `applied` in the settings name the new release.

## Example

Its header is the example [repo-migration.example.json](../../../contracts/repo-migration.example.json).

```markdown
---
version: 0.2.0
from: 0.1.0
released: "2027-01-05"
files: [tools/repo/, justfile, docs/conventions/settings.yaml]
after: [just check, just lists]
---
# Migration to 0.2.0

## What changed
Roles and kinds are files (tadr-11); the settings gain `models` and `places.roles`.

## Steps
1. Add `models: { description: …, names: [haiku, sonnet, opus] }` to the settings.
2. Run `just lists` to write `docs/roles/README.md`.
```

## The views

```sql
CREATE VIEW migrations AS
WITH m AS (
  SELECT f.path AS path,
    MAX(CASE WHEN x.key = 'version' THEN x.value END) AS version,
    MAX(CASE WHEN x.key = 'from' THEN x.value END) AS from_version,
    MAX(CASE WHEN x.key = 'released' THEN x.value END) AS released
  FROM files f JOIN fields x ON x.path = f.path AND x.idx = -1
  WHERE f.kind = 'migration'
  GROUP BY f.path
), v AS (SELECT m.*, substr(version, instr(version, '.') + 1) AS rest FROM m)
SELECT CAST(path AS TEXT) AS path, CAST(version AS TEXT) AS version,
  CAST(from_version AS TEXT) AS from_version, CAST(released AS TEXT) AS released,
  CAST(substr(version, 1, instr(version, '.') - 1) AS INTEGER) AS major,
  CAST(substr(rest, 1, instr(rest, '.') - 1) AS INTEGER) AS minor,
  CAST(substr(rest, instr(rest, '.') + 1) AS INTEGER) AS patch
FROM v;

CREATE VIEW migration_files AS
SELECT m.version AS version, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS path
FROM migrations m JOIN fields x ON x.path = m.path AND x.key = 'files';

CREATE VIEW migration_after AS
SELECT m.version AS version, CAST(x.idx AS INTEGER) AS idx, CAST(x.value AS TEXT) AS gate
FROM migrations m JOIN fields x ON x.path = m.path AND x.key = 'after';
```

Versions sort by `major, minor, patch`, never as text. The walk from a project's version:
`WITH RECURSIVE w(v) AS (SELECT ?1 UNION ALL SELECT m.version FROM migrations m JOIN w ON m.from_version = w.v) SELECT v FROM w`.

## Changes

- 2026-12-24, docs-141: the first one written, 0.3.0; a GitHub copy carries the folder.
- 0.1, 2026-12-18, D-76: first draft; three-part versions; steps in the body, gates in `after`.
