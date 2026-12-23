# Requirements: what the owner wants now, and every change on the way

*Status: accepted, 2026-11-30, with its ADR, asked by the owner in
R-20261130-2.
Decided by [tadr-7](../adr/template/tadr-7-requests-by-session-and-a-requirements-ledger.md); tasks
D-6
and D-7.*

## The short answer

Three layers, each with one job:

| Layer | Holds | Changes by | Truth or copy |
|---|---|---|---|
| **Request** `msg-20261130-4` | What the owner said, word for word | appended, never edited | truth, a text file |
| **Requirement** `req-12` | One thing the product must do, as it stands now, and every change to it | an event appended to its history | truth, a text file |
| **The index** | Every requirement, every event, every task and commit that served it, queryable | rebuilt from the files | copy, SQLite |

So a requirement *is* in the database, with its whole history, but the database is built from the
files and never the other way round.

## Why the files are the truth, not SQLite

- **Review.** Every change reaches `main` as a reviewable text diff; a SQLite file in git is a binary
  blob that nobody can read in a pull request.
- **Merge.** Two branches that each change a text record merge line by line; two copies of one
  database file cannot merge at all.
- **Safety.** A lost or corrupt `.index/` costs one rebuild; the owner's words live in plain files.
- tadr-4 weighed the database as the truth and rejected it for these reasons; tadr-5 kept that.

## The records

```
records/
  requests/2026/11/2026-11-30-2-scale-and-sqlite.md     one file per session; a section per message
  requirements/2026/11/req-12-an-export-button-on-the-report.md   one file per requirement, by the day of its first event; area is a header field; report.md lists one area
```

A requirement's file:

```markdown
---
id: "req-12"
title: "An export button on the report"
state: "wanted"          # wanted · met · dropped
area: "report"
---
# req-12 — An export button on the report

## Now
The report page has an Export button that downloads CSV only.

## History
- 2026-11-30 · msg-20261130-4 · added · An Export button on the report, CSV and PDF
- 2026-12-02 · msg-20261202-1 · dropped · "delete this button"
- 2026-12-09 · msg-20261209-3 · restored · back, CSV only
```

`## History` is append-only, checked byte for byte as a request is. `## Now` is rewritten by each event
and always says what is true today. A task names what it serves: `for: [req-12]`; an undo names what it
reverses: `undoes: [feat-7]`.

## The back and forth, step by step

| The owner says | Command | What follows, by script |
|---|---|---|
| "add an export button" | `just want "An export button on the report" msg-20261130-4` | req-12 `wanted`, history `added`; then `just task M2 "Build the export button" --kind feat --for req-12` → feat-7 |
| (feat-7 lands) | `just land feat-7 "…"` | When every task for req-12 is done, req-12 is `met` |
| "delete this button" | `just drop req-12 msg-20261202-1 "<why>"` | req-12 `dropped`; its open tasks are dropped with it; each done task (feat-7, commit `abc1234`) gets an undo task, fix-11 "Undo feat-7", `for: [req-12]`, `undoes: [feat-7]`, naming the commits to revert |
| "bring it back, CSV only" | `just change req-12 msg-20261209-3 "back, CSV only"` | req-12 `wanted` again; history `restored`; a new task for what differs from before |

`just req req-12` prints the whole story from the index: each event with the owner's words, each task
with its state and commit, and what is on `main` now. `just reqs [--state s] [--area a]` lists them.

## What the checks hold (S-15)

- Every event cites a request that exists, and its date is that request's date or later.
- A history only grows; the header's state equals the last event's.
- No open task serves a dropped requirement; a dropped requirement with done tasks has an undo task.
- Every `for:` and `undoes:` names a record that exists. These last two warn; the first two fail
  (2026-12-19, design-83, the checks diet).

Built by D-7 (2026-11-30): `want` takes `--area <a>` (default `general`); the last task done writes a
`met` event whose words name that task ("feat-1 done; every task for it done") and which cites the
requirement's last request only to satisfy S-15: it is not the owner's words, so `just req` prints no
"the owner:" line for it. `change` on a dropped requirement drops its open undo tasks; only an undo task
not dropped counts as the undo; an undo task is in the done task's milestone, its
body names the commit whose message has `Task: <ID>`. The check is `tools/repo/src/check/requirements/`.

## In the workflow

[Workflow §1](../workflow/from-message-to-task.md) sorts each point of a message into a question, an
ADR, a task or a doc change; a requirement event joins them, and comes first whenever the point says
what the product must do. The coordinating session writes requirements in the main checkout
([tadr-6](../adr/template/tadr-6-trunk-based-branches-releases-by-tag-records-on-main.md)).

## Scale

About 1,800 request files a year, in month folders; requirements, hundreds, one generated list by area.
The index answers `just req` in milliseconds ([reference/sqlite.md](../reference/sqlite.md)).
