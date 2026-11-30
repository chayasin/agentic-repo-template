---
id: "ADR-0009"
status: "accepted"
date: "2026-11-30"
summary: "A task or question file lives in folders named by its ID's range: hundreds inside thousands; people read the generated views"
status_note: "carried from the template"
amends: ["ADR-0007"]
---
# ADR-0009 — Tasks and questions are filed by their ID

- **Status:** accepted · **Date:** 2026-11-30
- **Source:** the design [folders](../design/folders.md)

## Context

[ADR-0007](0007-requests-by-session-and-a-requirements-ledger.md) put tasks in one folder per milestone.
Under a heavy AI workload a project makes about 10,000 tasks a year, and the "Later" milestone keeps
growing forever, so one milestone's folder would pass the 200-entry limit within weeks. A task's file
never moves (ADR-0004), so its folder must be known when it is made and never depend on its state or
its milestone's size.

## Decision

1. **A task's folder is its ID's range**: `records/tasks/<letter>/<thousands>/<hundreds>/<id>-<slug>.md`,
   for example `records/tasks/b/1000-1999/1200-1299/b-1234-the-export-button.md`. A question is the same
   under `records/questions/`, without the letter level: `0-999/0-99/q-12-…`. The path follows from the
   ID alone, and no folder holds more than 100 records, or 10 ranges, until 200,000 records of a letter.
2. **A task's ID, and so its letter, is fixed for good when it is made**, by the milestone it is made
   in. A task that moves to another milestone keeps its ID and its file; only its `milestone` field
   changes. S-5 checks the letter against the milestone only on a task file new since the commit where
   the branch left `main`, the base S-9 already uses.
3. **People read generated views, not the range folders**: the board (`tasks/README.md`), each
   milestone's open list (`tasks/m1-design.md`, by group), the done lists by day
   (`tasks/done/2026/11/2026-11-30.md`, with a map per month and year), and the questions' README (open
   ones) with the answered ones in month pages. Any list that would pass 150 lines is split by the
   generator: by group, then into numbered pages. Each range folder's own map lists its records.
4. Sessions and requests stay by date; requirements by area (ADR-0007).
5. **Made once**: the existing 16 tasks and 3 questions move once, by `just move`, with a `Tree-Move:`
   line (S-9) and every path link rewritten; the tools learn the nested folders (the next free ID, the
   lists, S-3's names, S-5's letter rule, S-8's maps and `mapHop`), and `done.md` gives way to the day
   lists.

## Consequences

- After that one move, no task or question ever moves, whatever its state or milestone; tools find a
  file from its ID without the index.
- Every list stays under 150 lines, split into pages when the work in hand is large, as the Later
  milestone's will be; history is in the day lists and in the index
  (`just find --kind task --status done`).
- A task's letter may name a milestone it no longer belongs to; its `milestone` field is the truth.
