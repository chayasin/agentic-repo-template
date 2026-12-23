---
id: "tadr-4"
status: "accepted"
date: "2026-11-30"
topic: "records"
summary: "A record (message, question, task, session) is one file with a header; the files are the truth; Turso indexes the repo; every list is generated"
status_note: "carried from the template; point 2's engine amended by tadr-5"
amends: []
---
# tadr-4 — A record is one file; Turso indexes the repo and every list is generated

- **Status:** accepted · **Date:** 2026-11-30, carried from the template
- **The design:** [finding files](../../design/finding-files/README.md), [the structure check](../../design/structure-check/README.md)

## Context

Lists kept by hand drift. A task that changes file when it is done breaks its links. Finding a fact
means opening files one by one. The owner reviews every change as a pull request
([tadr-2](tadr-2-a-branch-and-a-pull-request-per-task.md)), and branches must merge without losing
records.

## Decision

1. **Records are one markdown file each, with a YAML header of fixed fields**
   ([headers](../../conventions/headers.md)): the owner's messages, questions, tasks and sessions, under
   `records/`. ADRs carry a header too. Records point at each other by ID, not by path.
2. **The files are the truth.** A [Turso](https://github.com/tursodatabase/turso) database,
   `.index/repo.db`, is built from them by `just index`. It is ignored by git, never edited by hand,
   and can be deleted and rebuilt at any time. Every `just find`, `just related` and `just symbol`
   first redoes the files that changed.
3. **Every list is generated** by `just lists`: each records folder's README, the ADR index, the board
   and `status.md`. Lists are committed and never edited by hand; `just check` fails on a stale one.
4. **Prose stays a doc**: the principles, the architecture, the designs, the contracts and the ADRs'
   reasons. The database indexes them but does not hold them.
5. **Local only.** No file of the repo is sent to a service; no vector search unless the owner asks.

## Considered

- **The database file as the truth, committed to git:** rejected. Its diffs cannot be reviewed, two
  branches that each add a record clash, and plain SQLite cannot open a file with Turso's search index
  ([reference/turso.md](../../reference/turso.md)).
- **A text dump of the database as the truth:** rejected. Reviewable but noisy, and every branch edits
  the same file.

## Consequences

- Lists stop drifting, a task never moves, the next free ID comes from the files, and the owner still
  reviews plain text.
- Turso is beta and its full-text search is experimental. A failure costs only the tool, because the
  files are untouched. Using another engine needs the owner's word.
