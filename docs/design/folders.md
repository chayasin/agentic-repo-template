# Folders a person can browse, at any size

*Status: accepted, 2026-11-30, with [ADR-0009](../adr/0009-tasks-and-questions-are-filed-by-their-id.md); was accepted with ADR-0007. The need: "18000
files in single folder is fine for you to search, but its not good for human to look up". Decided by
[ADR-0007](../adr/0007-requests-by-session-and-a-requirements-ledger.md).*

## The short answer

Records grow forever, so each kind is cut by what a person looks for: time for what happened, the ID
for tasks and questions (read by milestone), the area for requirements. **No folder holds more than
200 entries**, a setting the check holds (S-16), and each folder's generated `README.md` is a screen or
two.

```
records/
  README.md                          where to start: today, this month, the open work
  requests/2026/11/                  the owner's words: one file per session
    README.md                        the month: each day, each session, its first line
    2026-11-30-2-scale-and-sqlite.md     ## R-20261130-1 · 10:02, ## R-20261130-2 · 10:31, …
  requests/2026/README.md            the year: each month, how many sessions and messages
  sessions/2026/11/                  what each session did, and its Now
    2026-11-30-2-scale-and-sqlite.md
  tasks/
    README.md                        the board: each milestone, Next, what waits on the owner
    m1-design.md                     one milestone's open work, by group; split into pages past 150 lines
    done/2026/11/2026-11-30.md       what was done that day; a map per month and per year
    d/0-999/0-99/                    the files, by ID range: at most 100 here, 10 ranges above
      README.md                      each task in the range, its state and title
      d-3-the-code-structure.md
    b/1000-1999/1200-1299/b-1234-the-export-button.md
  requirements/
    README.md                        each area: wanted, met, dropped
    report/rq-12-an-export-button-on-the-report.md
  questions/
    README.md                        the open ones; answered ones in month pages beside it
    0-999/0-99/q-12-which-branching-strategy.md     by ID range, as tasks
```

## Why this cut

| Kind | A person asks | Cut by | Size at 50 messages a day |
|---|---|---|---|
| Requests | "what did I say last Tuesday?" | year, month | about 150 files a month, one per session |
| Sessions | "what was done that day?" | year, month, beside the requests of the same name | about 150 a month |
| Tasks | "what is open in M2?", "what was done on the 30th?" | the files by ID range; people read the board, the milestone lists and the day lists | 10,000 a year: 100 a range folder, about 27 a day list |
| Requirements | "what does the report do now?" | area | dozens an area |
| Questions | "what waits on me?" | ID range; the open ones listed first in the README | up to thousands a year |

A request and its session share the date, the number in the day and the slug, so the month folders of
`requests/` and `sessions/` read side by side.

## The rules

- **A record's file never moves**: an ID, not a path, links records (ADR-0004); the folder comes from
  the record's own date, ID or area when it is made. `just move` is the one way to move.
- **Every folder has its map**, generated, never edited by hand (S-8), and none passes 150 lines: a
  month's map lists days, then sessions, one line each.
- **The limit is a setting**, `maxEntries: 200`, one place; a folder that reaches it fails S-16, naming
  the cut to make.
- **Agents do not browse**: they ask the index (`just find --kind request --under records/requests/2026/11`).
  The folders are for people; the index serves both.

## Moving the existing records

*Done once by `repo regroup`, now refused; its commit carried a `Tree-Move:` line (S-9).* Each day's old request
files became sections of the day's first session's file, `R-YYYYMMDD-k` by their order, their words byte
for byte, their time from the commit that added them; a day with no session got `YYYY-MM-DD-0-day.md`.
Sessions went into `YYYY/MM/` with their number in the file name, and every link and `from:` now
names a message by its ID and anchor. The old names are gone from the settings, so S-3 fails one.

A message is captured by Claude Code's `UserPromptSubmit` hook (`repo capture`: one append to
`repo-inbox/`, one file per message, no lock, no commit) and filed by `repo request --flush` under the records lock, which
commits only the requests folder, as `records: R-YYYYMMDD-k`; a failed flush deletes nothing.
The template's flat tasks and questions move once, by `repo file-by-id` (`--dry-run` lists the moves
and changes nothing): `git mv` of each to its range folder, `records/tasks/done.md` to
`records/tasks/done/README.md`, every path link rewritten as `just move` does, the `flat` setting removed
in the settings, and the lists written. The commit that holds it carries a `Tree-Move:` line (S-9). From
then on S-3 fails a task or question outside its ID's folder.

## The generated lists, and when one splits

A list that would pass `pageLines` (150) is split by the generator and never by hand: a milestone's
open list by group, one page per group (`m1-design-<group>.md`), a long group into numbered pages
(`…-1.md`, `…-2.md`), the list itself becoming the index of its pages; a day's done list the same. The
pages are rewritten, and the ones no longer needed removed, on each `just lists`.

| List | Where | Holds |
|---|---|---|
| The board | `tasks/README.md` | each milestone's counts, Next, a link to the done lists and the letter folders |
| A milestone's open list | `tasks/m1-design.md` | open tasks by group, with pages past the limit |
| Done, by day | `tasks/done/2026/11/2026-11-30.md`, a map per month, year and `done/` | tasks closed that day, newest first |
| A range's map | `tasks/d/0-999/0-99/README.md`, and each folder above it | each record and its state, or each folder and its count |
| The questions | `questions/README.md` | the open ones as a table; answered ones in `answered-YYYY-MM.md` pages |
