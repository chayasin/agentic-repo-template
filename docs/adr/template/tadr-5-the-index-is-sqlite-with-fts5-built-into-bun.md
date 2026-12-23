---
id: "tadr-5"
status: "accepted"
date: "2026-11-30"
topic: "code-tools"
summary: "The index is SQLite with FTS5, built into Bun: no dependency; Thai found by a trigram index over docs and records"
status_note: "asked for and approved by the owner in R-20261130-2"
amends: ["tadr-4"]
---
# tadr-5 — The index is SQLite with FTS5, built into Bun

- **Status:** accepted · **Date:** 2026-11-30, accepted by the owner in
  R-20261130-2
- **Source:** the owner's message R-20261130-1;
  task D-4;
  the measurements in [reference/sqlite.md](../../reference/sqlite.md)

## Context

[tadr-4](tadr-4-records-are-files-and-turso-indexes-them.md) built the index on Turso, whose
full-text search is experimental. Measured on a year of records (23,539 files), Turso took 90 s to
build the index and 1.9 s per `just find`, and a filter by kind lost every result once requests
outnumbered the rest. The owner asked for plain SQLite, and some requests are written in Thai.

## Decision

1. **The index is a SQLite database, `bun:sqlite`**, with its FTS5 full-text search. It replaces
   point 2's Turso in tadr-4; the rest of tadr-4 stands: the files are the truth, the database is
   ignored by git, rebuilt and never edited.
2. **Two search indexes over the same sections:** `porter unicode61`, which stems English words, for
   everything; and `trigram` over the markdown files, so Thai, written without spaces, is found inside a
   sentence. A query with a letter outside the Latin script uses the trigram index.
3. **A file is read again only when its time or size changed**, then its hash decides.
4. **The database file's name carries the schema's number** (`.index/index-<n>.sqlite`, a setting); a
   new schema is a new file, and the old one may be deleted.
5. The repo's tools have **no database dependency**: SQLite comes with Bun.

## Consequences

- At a year's scale: 5.4 s to build from nothing, 0.08 s to refresh when nothing changed, 0.15 s per
  search, filters applied before the limit ([reference/sqlite.md](../../reference/sqlite.md)).
- The index is about four times the text it holds, most of it the trigram index: about 90 MB at
  23,539 files. It is a local cache and can be deleted.
- A trigram query term needs three letters or more; a shorter one finds nothing on its own.
- Any `sqlite3` can open the file, for a look by hand.
