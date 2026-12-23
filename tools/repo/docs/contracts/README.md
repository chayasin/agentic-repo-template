# Contracts — what one part promises another

*Status: draft, version 0.2, 2026-12-19, task feat-112 (0.1: `contracts/schemas/`, `contracts/fixtures/`
and a file per invalid case). The folder map ([conventions §8](../../../../docs/conventions/docs.md)) and the
contract of the contracts: where they live and how their examples are written. A contract's doc comes
first, then its JSON Schema, example and cases ([workflow §4](../../../../docs/workflow/checks-and-done.md)).
Each doc's status line holds its own status and version.*

| Folder | What |
|---|---|
| [repo/](repo/README.md) | The template's own formats: role, kind, area files; lesson tag, review verdict, land lines; task, ADR, POC card; IDs; their typed SQLite views |

## Where contracts live

| Whose | Doc | Schema, example, cases |
|---|---|---|
| The tool's: the template's own formats | here, `tools/repo/docs/contracts/` | [tools/repo/contracts/](../../contracts/README.md) |
| The project's | `docs/contracts/`, created with its first contract | `contracts/`, beside an OpenAPI file if any |

A project never changes the tool's contracts; it takes them with a template update. `repo contracts`
checks both folders, the same way, on every `just check`.

## A schema's three files

Each schema `<name>.json` (JSON Schema, draft 2020-12) has beside it, in the same folder:

- `<name>.example.json`: one document the schema accepts.
- `<name>.cases.tsv`: each case is a change to the example; most must be refused.

A schema with no example of its own is fine when a schema with one reaches it by `$ref` (a shared
`$defs` file); any other schema without one fails. Schema file names are unique across subfolders.
The one exception: `tools/repo/contracts/` with no example and no cases at all, as in a published
copy, which ships the tool's schemas alone; there each schema is still built, and the settings file
still checked against `repo-settings.json`.

## The cases file

Tab-separated, UTF-8, a header line, then a row per change:

```
case	path	value	expect
missing-model	model
name-not-kebab	name	"Builder"
unknown-field	+group	"x"
reviewer	model	"opus"	accepted
reviewer	tools	["Read", "Grep"]
```

| Column | Holds |
|---|---|
| `case` | The case's name, kebab-case; the contract's doc explains it by this name |
| `path` | Where in the example: keys joined by `.`, a list item by its number from 0 (`reads.1`); empty is the whole document. **`+` before the last key adds it** (`+group`, `readsWhen.+a rule`, `reads.+2` one past the end) |
| `value` | JSON put at the path, replacing what is there, or adding it when the path is marked `+`. **Empty removes** the field or item, for a "missing" case |
| `expect` | `refused` or empty (the default), or `accepted`; one row saying `accepted` makes the whole case accepted |

Rows with the same case name apply together, in order, so a case can change more than one place.
`repo contracts` applies each case to the example and checks the schema refuses it, or accepts it
when `expect` says so. A path not in the example (a missing parent, an unmarked last key the example
lacks, an item past the end) fails the check, and so does a `+` key the example already has, so a
typo never passes as a refusal. The header may stop at `value` when no case is accepted. A key
holding `.` or a tab, or starting with `+`, cannot be named; no format here has one.

## Changes

- 2026-12-19, feat-112: 0.2. The tool's contracts moved under the tool (docs here, schemas in
  `tools/repo/contracts/`); the project's `contracts/` and `docs/contracts/` start absent. Fixtures
  became one example and one cases file per schema (163 invalid files became rows); the published
  template leaves the tool's examples and cases out. A key a case adds is marked `+`.
