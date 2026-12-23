# Finding files: for people, and for agents

*Status: accepted, 2026-11-30, carried from the template
([tadr-4](../../adr/template/tadr-4-records-are-files-and-turso-indexes-them.md),
[tadr-5](../../adr/template/tadr-5-the-index-is-sqlite-with-fts5-built-into-bun.md)). What each agent reads:
[conventions §10](../../conventions/context.md).*

## The short answer

Two layers over the same files. People see the folders. Agents see a layer of metadata laid over the
folders, which they query by words, metadata and relations. The layer never moves a file; without it
the folders are whole.

| | For people | For agents |
|---|---|---|
| How they find | Open a folder, read its map, follow a link | Query the layer: words, metadata, relations; `grep` for an exact string; each folder's README for where next |
| What it rests on | Folders with one job, a `README.md` map in each, clear names, short docs | Each file's header, each folder's README, and facts derived from the files, in a database |
| Truth | The files | The same files; the database is only a copy, and can be deleted |
| Kept right by | The conventions and the structure check | The structure check, and a rebuild on every command |
| Detail | [for-people.md](for-people.md) | [for-agents.md](for-agents.md) |

People never need the layer. Agents may still open folders, but they query first: it finds code and
docs together. Both start from the same `README.md` in each folder: one map, read by both.
