# The tools in Rust: how they stay fast at a year of records

*Status: accepted, 2026-11-30, with its ADR, asked by the owner in
R-20261130-5, who found run times of 0.8 to 5.0 seconds too slow. Decided by
[tadr-8](../adr/template/tadr-8-the-repo-s-tools-are-rust-the-product-s-stack-is-the-project-s.md); built in
[tools/repo](../../tools/repo/README.md), task D-8. Status 2026-11-30: there is no `just bench`; the budgets are measured by hand, a bench is future.*

## The short answer

One Rust binary, `repo`, does all the repo's own work. The speed comes from three choices, and Rust
on top:

1. **Look only at what changed.** Every command first compares each file's time and size with the
   index, and reads only the files that differ. Nothing reads 18,000 requests to check one change.
2. **Answer from indexed tables, not by rescanning.** A check is a join over the index (links against
   files, a folder's map against its entries), with hash sets in memory: linear, never one list
   searched for every file.
3. **Small folders.** Year and month folders ([folders](folders.md)) cap every folder and every
   generated list, so a person can browse them and the walk can run in parallel.

Rust removes Bun's start (about 20 ms a command), parses changed files in parallel (`rayon`), and
bundles SQLite with FTS5 in the binary.

## Measured

The same copy of the repo with a year of generated records: 23,551 files, 18,000 requests. Bun 1.3.14
against `repo` 0.1 (Rust 1.100.1), macOS arm64, 2026-11-30, each the mean of ten runs.

| Step | TypeScript, Bun | Rust, flat folders | Rust, month folders |
|---|---|---|---|
| Links check (S-6) | 795 ms | | |
| Maps check (S-8) | 4,449 ms | S-6 and S-8 together, refresh included: 112 ms | 90 ms |
| Stale lists | 5,035 ms | to port | to port |
| Refresh when nothing changed | 80 ms | 37 ms | 31 ms |
| `find`, refresh included | 160 ms | 103 ms | 49 ms |
| Build from nothing | 5.4 s | 3.7 s | |

For comparison, `git status` on the same tree takes 29 ms, and 34 ms with git's file monitor:
the 25 ms walk is near what the filesystem allows. The old 4.4 s and 5.0 s were a list searched for
every file (23,551 × 23,551) and every list regenerated on every check; the language was a small part.

## The budgets, measured by hand

At 25,000 files, on the owner's machine: a refresh under 40 ms; `find` under 60 ms; `check` under
150 ms when a few files changed; a build from nothing under 5 s. They are measured by hand; a `just bench`
that fails over a budget is future work. Next, when needed: skip stat-ing a closed month whose folder's time is unchanged, which
brings the refresh near 5 ms.

## How the work is split

| Module | Job |
|---|---|
| `walk` | Every file and folder, with time and size; a parallel walk, skipping the settings' folders |
| `read`, `markdown` | One file into its title, status, sections, links and IDs; pure |
| `kinds`, `settings` | A path's kind from the settings' places; the settings read once |
| `store`, `build` | The SQLite schema and FTS5 tables; the refresh, one transaction |
| `search` | `find`: English stemmed, Thai by trigrams, filters inside the query |
| `check/` | One file per check, each a query over the index and the walk |

## The port, in steps (D-8)

Each step moves commands from `tools/index` (TypeScript) to `tools/repo` with their tests, and the
`justfile` points at the new command in the same change. The TypeScript was deleted at the end (D-27).

1. Done: the walk, the index, `find`, S-6 and S-8, the bench numbers above.
2. `related`, `symbol`, `sql`; the rest of the structure check (S-1 to S-5, S-7, S-9 to S-14),
   incremental; the comment check for Rust.
3. The lists, built from the index and written only where their inputs changed.
4. The record commands (`request`, `ask`, `answer`, `task`, `done`, `session`, `adr`), with the new
   folders ([folders](folders.md)) and the requirements ([requirements](requirements.md)).
5. The branch commands (`start`, `land`, `release`, `hotfix`, `branches`); a bench in CI, future; the
   TypeScript tools removed.
