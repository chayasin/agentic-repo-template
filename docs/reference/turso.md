# Turso — what it can do for the index

*Measured 2026-11-25 on `@tursodatabase/database` 0.8.4 (npm), Bun 1.3.14, macOS arm64, with a throwaway
script that is not kept. Documented: [full-text search](https://docs.turso.tech/sql-reference/functions/fts),
[CREATE INDEX](https://docs.turso.tech/sql-reference/statements/create-index),
[code indexing guide](https://docs.turso.tech/guides/code-indexing),
[CLI options](https://docs.turso.tech/sql-reference/cli/command-line-options),
[MCP server](https://turso.tech/blog/introducing-the-turso-database-mcp-server) (2025-08-27). Used by
[tadr-4](../adr/template/tadr-4-records-are-files-and-turso-indexes-them.md). Measured in the project the
template comes from.*

| Fact | Source |
|---|---|
| Full-text search is behind the experimental switch `index_method`: `connect(path, { experimental: ["index_method"] })` in JavaScript, `--experimental-index-method` in the CLI | documented; the JavaScript switch measured |
| The npm package `@tursodatabase/database` runs under Bun 1.3.14 | measured |
| `CREATE INDEX … USING fts (heading, body) WITH (weights = 'heading=2.0,body=1.0')` works; `fts_match` filters; with `fts_score`, a higher score is more relevant | measured |
| Phrase (`"tab sharing"`) and field (`body:sharing`) queries work | measured |
| Prefix search (`shar*`) finds nothing. The default tokenizer does not stem: `share` does not find `sharing` | measured |
| Thai works with `WITH (tokenizer = 'ngram')`: `ทดสอบ` and `รายงาน` are found inside unspaced text. `ngram` also finds `pane` inside `panel` | measured |
| A per-column tokenizer (`USING fts (body WITH tokenizer=ngram)`) is a syntax error in 0.8.4, though the docs show it | measured |
| An `UPDATE` is reflected in the index | measured |
| A file-backed database keeps its index when reopened | measured |
| Plain `sqlite3` cannot open a file that holds a Turso full-text index ("malformed database schema … near USING") | measured |
| `tursodb --mcp <file>` starts an MCP server with nine tools (open, current, list tables, describe, query, insert, update, delete, schema change). `--readonly` exists; whether it holds under `--mcp` is undocumented | documented |
| Turso is beta; experimental features "may change in future releases"; segments are not merged automatically (`OPTIMIZE INDEX`) | documented |
| The latest npm releases on 2026-11-25: 0.8.4, and 0.9.0-pre.6 | npm |
| `fts_score` returns 0 for every row when its query is a bound parameter (`?`); with the query written into the SQL as a string literal it scores correctly. `fts_match` works either way | measured, 0.8.4, 2026-11-26 |
| `fts_score` returns 0 for every row inside a join (`sections s JOIN files f`), even with a literal query | measured, 0.8.4, 2026-11-26 |
| Indexing a repo of 227 files into a file-backed database with an `fts` index: 944 ms the first time; 4 ms when no file changed | measured, 0.8.4, 2026-11-26 |

