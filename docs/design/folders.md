# Folders a person can browse, at any size

*Revised 2026-12-19, feat-98 (D-98): **one filing rule for every record**, `records/<family>/YYYY/MM/<id>-<slug>.md` by the day it opened (owner, R-20261218-39 to -41); the ID-range folders of tadr-9 are no longer written, and the files in them moved in 59ef202 (feat-100, D-100).*

*Status: accepted, 2026-11-30, with [tadr-9](../adr/template/tadr-9-tasks-and-questions-are-filed-by-their-id.md), approved in
R-20261130-16,
asked by the owner in R-20261130-14;
was accepted with tadr-7. First asked by the owner in
R-20261130-5: 18,000
files in one folder suit a search, not a person looking one up. Decided by
[tadr-7](../adr/template/tadr-7-requests-by-session-and-a-requirements-ledger.md); tasks D-6 and D-7.*
*2026-12-19, feat-113: ADRs too, `docs/adr/YYYY/MM/adr-<n>-<slug>.md` by `date`; the owner, msg-20261219-23.*
*2026-12-22, docs-118: the day-folder switch point as feat-120 built it, and its known bound.*
*2026-12-22, design-127: the template's own ADRs apart and flat, `docs/adr/template/tadr-<n>-<slug>.md`; a project's stay by date (tadr-16).*

## The short answer

**Every new record is filed `<place>/YYYY/MM/<id>-<slug>.md` by the day it opened**, one function in
`tools/repo` for tasks, questions, requests, sessions and ADRs (by `date`; the template's own `tadr` excepted, flat in `docs/adr/template/`). A month switches to day folders, `DD/`, while it still has room for one folder for each day left in it (room: the smaller of `maxEntries`, 200, S-16, and 45 lines under `pageLines`); files already filed stay. **No folder holds more than 200
entries**, and each folder's generated `README.md` is a screen or two. Finding a record is the index's
job (`just find`), never a path computed from its ID. The old range folders are gone (the move ran in
59ef202, D-100). `records/upstream/` stays by project, a named exception. Requirements are still filed by
area until feat-102 moves them.

```
records/
  README.md                          where to start: today, this month, the open work
  requests/2026/11/                  the owner's words: one file per session
    2026-11-30-2-scale-and-sqlite.md     ## msg-20261130-1 · 10:02, ## msg-20261130-2 · 10:31, …
  sessions/2026/11/                  what each session did, and its Now
  tasks/
    README.md                        the board: each milestone, Next, what waits on the owner
    m1-design.md                     one milestone's open work, by group; split into pages past 150 lines
    done/2026/11/2026-11-30.md       what was done that day; a map per month and per year
    2026/12/feat-98-one-filing-function.md     a month's tasks; README.md maps them; near the switch point, 2026/12/19/…
  questions/2026/12/question-12-which-branching-strategy.md     the open ones listed in README.md
  requirements/
    README.md                        each area: wanted, met, dropped
    report/rq-12-an-export-button-on-the-report.md
```

## Why this cut

| Kind | A person asks | Cut by |
|---|---|---|
| Requests, sessions | "what did I say, do last Tuesday?" | year, month; a request and its session share the name, so the folders read side by side |
| Tasks | "what is open in M2?", "what was done on the 30th?" | the day opened; people read the board, the milestone lists and the day lists |
| Questions | "what waits on me?" | the day asked; the open ones listed first in the README |
| Requirements | "what does the report do now?" | area, for now |

## The rules

- **A record's file never moves**: an ID, not a path, links records (tadr-4); the folder comes from
  the record's own date when it is made. `just move` is the one way to move.
- **Every folder has its map**, generated, never edited by hand (S-8), and none passes 150 lines:
  a month switches to day folders while its map still has room (45 lines under `pageLines`, or at
  `maxEntries` if that is less), and a map past that room lists only its own files and links each day (2026-12-22, feat-120).
  Known bound: more than about 145 records of one kind in one day would overfill that day's map.
- **The limit is a setting**, `maxEntries: 200`, one place; a folder that reaches it fails S-16, naming
  the cut to make. S-3 fails a task or question under `YYYY/MM[/DD]` whose `opened` or `asked` is not
  in that folder.
- **Agents do not browse**: they ask the index (`just find --kind request --under records/requests/2026/11`).
  The folders are for people; the index serves both.

## Moving the existing records

*Done by D-6 (the one-time `repo regroup`, now refused), a `Tree-Move: D-6` line in its commit (S-9).* Each day's old request
files became sections of the day's first session's file, `R-YYYYMMDD-k` by their order, their words byte
for byte, their time from the commit that added them; a day with no session got `YYYY-MM-DD-0-day.md`.
Sessions went into `YYYY/MM/` with their number in the file name, and every link and `from:` now
names a message by its ID and anchor. Tasks and questions filed by ID range (D-34, `repo file-by-id`,
removed by D-98) moved to their date folders in D-100 by `repo move-to-dates` (`--dry-run` first), one `Tree-Move:` commit (59ef202).

A message is captured by Claude Code's `UserPromptSubmit` hook (`repo capture`: one append to
`repo-inbox/`, one file per message, no lock, no commit) and filed by `repo request --flush` under the records lock, which
commits only the requests folder, as `records: msg-YYYYMMDD-k`; a failed flush deletes nothing.

## The generated lists, and when one splits

A list that would pass `pageLines` (150) is split by the generator and never by hand: a milestone's
open list by group, one page per group (`m1-design-<group>.md`), a long group into numbered pages
(`…-1.md`, `…-2.md`), the list itself becoming the index of its pages; a day's done list the same. The
pages are rewritten, and the ones no longer needed removed, on each `just lists`.

| List | Where | Holds |
|---|---|---|
| The board | `tasks/README.md` | each milestone's counts, Next, a link to the done lists and the top folders |
| A milestone's open list | `tasks/m1-design.md` | open tasks by group, with pages past the limit |
| Done, by day | `tasks/done/2026/11/2026-11-30.md`, a map per month, year and `done/` | tasks closed that day, newest first |
| A folder's map | `tasks/2026/12/README.md`, and each folder above it | each record and its state, or each folder and its count |
| The questions | `questions/README.md` | the open ones as a table; answered ones in `answered-YYYY-MM.md` pages |
