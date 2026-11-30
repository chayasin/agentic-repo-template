# Finding files, for agents: a layer of metadata over the folders

*Part of [Finding files](README.md). Built in [tools/repo](../../../tools/repo/README.md).*

## The short answer

People see the folders. Agents see the same files through a **layer of metadata** laid over them, kept
in a database and keyed by each file's path. The layer never moves a file and never changes the tree;
delete it and the folders are as they were. Through it an agent asks three kinds of question at once:

```mermaid
flowchart TD
  tree["The folders and files: what people see, the truth"]
  written["Written metadata: each file's header and each folder's README.md (kind, status, summary, area, IDs)"]
  derived["Derived metadata: sections, symbols, links, imports, tests, the code part"]
  db[("The layer: .index/index-n.sqlite, SQLite")]
  tree --> written --> db
  tree --> derived --> db
  db --> ask["just find, just related, just symbol, just sql"]
```

| Kind of question | Example | How |
|---|---|---|
| **Words** | "review agent" | Full-text search, SQLite FTS5: English words stemmed, Thai by trigrams; `grep` stays for an exact string |
| **Metadata** | every proposed design doc; every task blocked on the owner | Filters on the header fields and the derived facts |
| **Relations** | what a file links to, what links to it, its tests, its part's page | The links, IDs and imports, followed both ways |

The filters narrow any command. Each folder's `README.md` tells an agent where to look next, the same
way it tells a person ([conventions: docs](../../conventions/docs.md)).

## The commands

| Command | Gives |
|---|---|
| `just find "<words>" [--kind k] [--status s] [--under path]` | Sections and code, best first: path, line, heading or symbol, one line each |
| `just related <path or ID>` | Links both ways, IDs, the part's page, the tests, the imports |
| `just symbol <name>` | Where it is defined, and every use |
| `just sql "<select>"` | Anything else, read-only |

## What the layer holds

| Metadata | From | Written or derived |
|---|---|---|
| Kind, status, date, summary, area, IDs, relations | the header of each doc and record ([headers](../../conventions/headers.md)) | written by the author |
| What a folder holds | each folder's `README.md`: its summary and its one line per file | written by the author |
| Sections, with heading and line range | every `.md` file | derived |
| Symbols, imports, tests, the code part | every `.ts`, `.tsx` and schema; code has no header and no comments, so all of it is derived | derived |
| Links and IDs, both ways | every file | derived |

## How it stays right

- **Rebuilt, never edited.** Every command first looks at each file's time and size, reads only
  those that changed, and redoes only those whose hash changed.
- **Local only.** No file of the repo is sent to a service.
- **No vector search.** Words, metadata and relations answer the questions; vectors
  come back only if the owner asks.
- **Speed**, at a year of records (about 25,000 files): a refresh in under 0.1 s, a search in
  under 0.2 s ([reference/sqlite.md](../../reference/sqlite.md)). A slower one is a bug.

## What is fixed, and what is a setting

| | What | How it changes |
|---|---|---|
| Fixed | The folders are the truth and the layer only overlays them; the layer is rebuilt, never edited; nothing leaves the machine | An ADR the owner accepts |
| Settings | What is indexed, the weights, the result limit: `tools/repo/src/search.rs` | One edit and a dated clause here |
| Growth | A new kind of metadata: a field in [headers](../../conventions/headers.md) or a reader, a table, a test first | The change itself |
