# The repo's own formats

*The folder map ([conventions §8](../../../../../docs/conventions/docs.md)). Draft contracts of the template's own
files, Phase 2 step 2 ([plan](../../../../../docs/design/adaptive/contracts.md)); each `0.x` until a tool reads it
([workflow §4](../../../../../docs/workflow/checks-and-done.md), point 5). Schemas, each with an example and
its cases: [tools/repo/contracts/](../../../contracts/README.md) ([the format](../README.md#the-cases-file)).*

| Contract | File it governs | Version | View |
|---|---|---|---|
| [role.md](role.md) | `docs/roles/<role>.md` | 0.1 | `roles`, `role_tools`, `role_reads`, `role_areas` |
| [kind.md](kind.md) | `docs/workflow/kinds/<kind>.md` | 0.2 | `kinds`, `kind_steps`, `kind_sections` |
| [area.md](area.md) | `docs/areas/<area>.md` | 0.1 | `areas`, `area_paths`, `area_docs`, `area_names`, `file_area` |
| [request.md](request.md) | a request file's `## msg-…` section | 0.1 | `requests` |
| [folder-agents.md](folder-agents.md) | `<folder>/AGENTS.md`, `<folder>/CLAUDE.md` | 0.1 | `folder_agents`, `folder_agent_rules`, `file_agents` |
| [lesson.md](lesson.md) | A lesson tag at the end of a brief line | 0.2 | `lessons`, `lesson_why`, `lesson_counts` |
| [verdict.md](verdict.md) | Line 1 of a review note, `refs/notes/review` | 0.2 | `reviews`, `task_reviews`, `review_notes` |
| [land.md](land.md) | A land's squash commit message, its lines | 0.2 | `lands`, `land_warnings`, `land_lessons`, `land_refs` |
| [ids.md](ids.md) | Every record's ID, `<word>-<n>`, and its file's place | 0.2 | `record_ids` |
| [task.md](task.md), [task-views.md](task-views.md) | `records/tasks/YYYY/MM/<id>-<slug>.md` | 0.1 | `tasks`, `task_links`, `task_sections`, `task_steps` |
| [adr.md](adr.md), [adr-views.md](adr-views.md) | `docs/adr/YYYY/MM/adr-<n>-<slug>.md`, `docs/adr/template/tadr-<n>-<slug>.md`, its header | 0.3 | `adrs`, `adr_amends`, `adr_disagreements` |
| [poc.md](poc.md) | `poc/<task id>-<slug>/README.md`, the card | 0.1 | `pocs`, `poc_promotes`, `poc_sections` |
| [doc-status.md](doc-status.md) | A doc's status line: `living` or `historical`, `reviewed` | 0.1 | `doc_status` |
| [chapter.md](chapter.md) | `docs/history/<nn>-<slug>.md` | 0.1 | `chapters`, `chapter_frozen` |
| [migration.md](migration.md) | `docs/migrations/<version>.md`, in the template | 0.1 | `migrations`, `migration_files`, `migration_after` |
| [settings/](settings/README.md) | `docs/conventions/settings.yaml`, whole; `repo contracts` validates the file | 0.3 | `settings`, `places`, `milestones`, `task_states`, `flow_knobs`, `adapt`, `template`, … |

## What every format here shares

- **A header and a body.** The file opens with a YAML header between `---` lines, as a record does
  ([headers](../../../../../docs/conventions/headers.md)). The schema judges the header read as a JSON object; the
  body has the rules its contract names. A format with no header of its own (a request's section, a
  folder's `AGENTS.md`) is judged as the object its contract defines, read from its body.
- **Schema names** are `repo-<format>.json`, so they never read like a product's own; a schema's
  example and cases share its name ([the format](../README.md#a-schemas-three-files)).
- **Shared parts** live in `repo-common.json`, `$defs`:
  - `name`: lowercase kebab-case, `^[a-z][a-z0-9]*(-[a-z0-9]+)*$`, at most 40 characters; equals the
    file's name without `.md` (the check).
  - `description`: one line, no leading or trailing space, at most 200 characters.
  - `path`: relative to the repo root; letters, digits, `_ . / -`; no `.` or `..` part, no `//`, no
    leading `/`, no glob. A path ending in `/` is a folder; read as its `README.md` where a file is meant.
  - `line`: one line, no leading or trailing space, at most 300 characters.
  - `kindName` and the IDs: [IDs](ids.md).
- **Unknown fields are invalid** (`additionalProperties: false`), so a typo fails at once. A new
  optional field is a minor version.
- **What the schema cannot see** (another file, a setting, the justfile) the structure check holds, as
  S-5 and S-6 do for records; each contract lists those cases apart.

## How a header lands in the index

The index keeps every header field as rows of `fields(path, key, idx, value)` (tadr-4, tadr-5).
Every header it reads lands by these rules (2026-12-19, feat-107: the index reads role, kind and area
files and the settings, and keeps nested values):

| Header value | Rows in `fields` |
|---|---|
| A scalar | one row, `idx = -1` |
| A list of scalars | one row per item, `idx` from 0 |
| A map | its entries as `<field>.<key>`, each by the two rules above |
| A list of maps | each map's scalars as `<field>.<key>`, `idx` = the map's place in the list |

Deeper nesting is not indexed, and no header here uses it; the settings file nests
deeper, by its own rule ([settings](settings/views.md)). The file's kind in `files.kind` comes
from its place: `role`, `task-kind`, `area`, `poc` (a card), `chapter`, `migration`; the places are
settings, beside the records' `places`; the settings file is `settings`.

## A format in a line

Lesson, verdict, land and a doc's status line live in a line of text, not a header. Each contract states the line's
grammar; the schema judges the **parsed object** (the examples are parsed objects) as 0.1 writes it.
A line that does not parse is not indexed, and the reader that meets it says so; an older form that
parses (a bare verdict, a land with `Task:` only) is indexed with what it has.

- **IDs** ([IDs](ids.md)): in a line, a task is one or two capitals or a lower-case word, then
  `-<n>`: `D-61`, or after D-70 `design-61` (`taskId`); a header writes the word form only
  (`taskWordId`, `adrId`, `questionId`, `reqId`); a request `msg-YYYYMMDD-n`, the alias
  `R-YYYYMMDD-n` ([request](request.md), `requestId`); a lesson `lesson-<n>` (`lessonId`, R-20261218-35); a commit full, 40 or 64 hex
  (`commit`); a `ref` is any of these, or a commit of 7 hex or more. A `date` is `YYYY-MM-DD`.
- They land in a table of their own, `items(kind, source, n, at, key, idx, value)`, flattened by the
  rules above. `kind` is `lesson`, `verdict`, `land` or `status`; `source` is the file, or the commit,
  it came from; `n` the line in the file (1 for a commit); `at` the time the source was made, git's
  `%cI` (`NULL` for a lesson or a status line: the file is current).

## The views

Each contract ends with its views: `CREATE VIEW` statements over `files` and `fields`. They are the
spec; the tool creates the same views when it is built ([build](../../../../../docs/design/adaptive/build.md)), with
a test that the examples and accepted cases, indexed, give the rows the contract says. A column's type comes from a
`CAST`, so `pragma table_info` reports it. A field left out gives `NULL` in a one-row view and no rows
in a list view; a default is applied in the view (`COALESCE`), never by each reader.

## Changes

- 2026-12-18, D-61: the folder, and role, kind, area at 0.1.
- 2026-12-18, design-69 (`D-69`): request and folder AGENTS.md at 0.1.
- 2026-12-18, D-68: lesson, verdict, land at 0.1; formats in a line, the `items` table; shared IDs.
- 2026-12-18, D-75: IDs, task, ADR, POC card at 0.1; kind at 0.2 (`letter` gone: the name is the ID's word).
- 2026-12-18, D-76: doc status, chapter, migration, settings at 0.1; the settings file checked whole.
- 2026-12-19, feat-104: settings at 0.2 (`branches.maxDiffLines` optional, deprecated).
- 2026-12-19, feat-105: settings at 0.3 (`branches.maxDiffLines` removed; breaking, a draft minor).
- 2026-12-19, feat-107: the index creates the role, kind, area, task, settings views, tested word for word.
- 2026-12-19, design-88: lesson, verdict, land at 0.2: the index fills `items` and creates their views.
- 2026-12-19, feat-112: the folder moved under the tool, `tools/repo/docs/contracts/repo/`, its schemas to
  `tools/repo/contracts/`; fixtures became an example and a cases file per schema ([format 0.2](../README.md#changes)).
