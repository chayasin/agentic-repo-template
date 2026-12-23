# SQLite — what it does for the index

*Measured 2026-11-30 on Bun 1.3.14 (SQLite 3.54.0, `bun:sqlite`), macOS arm64. Documented:
[FTS5](https://sqlite.org/fts5.html), including the
[trigram tokenizer](https://sqlite.org/fts5.html#the_trigram_tokenizer) and
[external content tables](https://sqlite.org/fts5.html#external_content_tables). Used by
[tadr-5](../adr/template/tadr-5-the-index-is-sqlite-with-fts5-built-into-bun.md). The scale run used a copy of
the repo with generated records, by a throwaway script that is not kept.*

| Fact | Source |
|---|---|
| `bun:sqlite` in Bun 1.3.14 is SQLite 3.54.0, with FTS5 and the `trigram` tokenizer | measured |
| An FTS5 table can index another table's rows (`content='sections'`) and be kept by triggers; a delete is the special `'delete'` insert with the old values | documented |
| `porter unicode61` stems English (`merges` finds `merge`); it does not cut Thai into words, so a Thai word inside a sentence is not found | documented; Thai measured |
| `trigram` finds any run of three or more characters, in any script, so Thai is found inside unspaced text; a term under three characters matches nothing | documented; measured |
| `bm25()` ranks, lower is more relevant, with a weight per column; `snippet()` returns the matched words in context | documented; measured |
| Turso, 23,539 files (18,000 requests, 3,600 tasks, 1,800 sessions): build from nothing 90 s (47 s with indexes on `path`), refresh 0.03 s, `find` 1.9 s, a kind filter 0 hits | measured |
| SQLite FTS5, the same files: build from nothing 5.4 s, refresh when nothing changed 0.08 s, `find` 0.15 s, a kind filter finds the ADR | measured |
| Listing and reading the time and size of those 23,539 files: 48 ms | measured |
| The database at that size: about 90 MB, after a checkpoint of its write-ahead log | measured |
