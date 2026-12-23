---
id: "tadr-15"
status: "accepted"
date: "2026-12-18"
topic: "records"
summary: "Records are filed by the day they opened; IDs are kind words with one number"
status_note: "taken by the owner in msg-20261219-23, ADRs by date too"
amends: ["tadr-1", "tadr-9"]
---
# tadr-15 — Records are filed by the day they opened; IDs are kind words with one number

- **Status:** accepted · **Date:** 2026-12-18; accepted 2026-12-19 by the owner, msg-20261219-23, with
  ADRs filed by date too (feat-113)
- **Source:** the owner, R-20261218-35 to R-20261218-42 and R-20261218-55; tasks D-70, D-100;
  the formats [IDs](../../../tools/repo/docs/contracts/repo/ids.md), [task](../../../tools/repo/docs/contracts/repo/task.md), [ADR](../../../tools/repo/docs/contracts/repo/adr.md)

## Context

[tadr-9](tadr-9-tasks-and-questions-are-filed-by-their-id.md) filed a task by its ID's range
(`d/0-999/0-99/`), so the path followed from the ID and no folder passed 100 records. It needed one
letter per milestone, a path rule per family, and range code in every tool. The owner asked for one
rule instead: "one standard, short to state" (R-20261218-42), so a prompt carries one line, not a rule
per family, and finding a record is the index's job.

## Decision

**Settled.** The owner said "do it" (R-20261218-39 to R-20261218-41), and the move below ran on the
coordinator's word. The one question left, ADR folders, the owner answered: date folders too
(msg-20261219-23, 2026-12-19); the ADR is accepted with no exception for ADRs.

1. **One filing rule for every record:** `<place>/YYYY/MM/<id>-<slug>.md`, by the day the record opened
   (a task's `opened`, a question's `asked`, an ADR's `date`); a month near [S-16](../../conventions/settings.yaml)'s
   `maxEntries` splits by day, `DD/`. The file never moves; a kind, milestone or area changed is a
   header edit. A path is never computed from an ID: `just find` and `just related` find it.
2. **One exception, named:** `records/upstream/` stays filed by project, `<project>.md`. It is reports
   about other projects, not a count of records of one family.
3. **An ID is `<word>-<n>`, lower case, one number per family:** a task's word is its kind
   (`feat-71`, `fix-72`, `design-73`), one count across kinds; `question-4`, `req-12`, `lesson-4`,
   `msg-20261218-30`, `adr-15`. The old forms (`D-61`, `Q-4`, `RQ-12`, `R-…`, `ADR-0011`) are read as
   aliases and never written; commits keep them forever. A task's old ID is its `alias` header field.
4. **The one-time move** is `repo move-to-dates`, run once on `main` by the coordinator (`--dry-run`
   first): every task and question moves to its date folder and takes its word ID, the same number
   (a number two letters shared is given once), headers and links follow, lists are rebuilt, one commit;
   run again it finds nothing. Each task whose number changed is printed in the move's output
   (`renumbered: B-3 -> feat-5`), and its old ID stays in `alias`. Requirements are filed by date by
   feat-102; ADRs by feat-113: `just adr` writes `docs/adr/YYYY/MM/adr-<n>-<slug>.md`, and the flat
   `00nn-<slug>.md` files move once by `repo move-to-dates` (2026-12-19, msg-20261219-23). This amends
   tadr-1's file name, `NNNN-<phrase>.md`.
5. tadr-9 is superseded by this ADR, accepted 2026-12-19. (2026-12-19: the range folders are gone,
   the move ran in 59ef202; the clause that read them alongside the date folders is dropped.)

## The owner's answer on ADR folders (2026-12-19)

Asked with two choices, ADRs flat as a named exception or by date too, the owner chose **by date too**
(msg-20261219-23): one rule for every record, no exception. The recommendation had been flat.

## Consequences

- No range code, no letter per milestone: one filing function, one ID parser (D-97, D-98, D-99).
- A path changes once, by the move; the old paths live on in commits and the aliases in headers.
- Humans read the generated lists (the board, milestone lists, day lists), as tadr-9 already asked.
- The settings `filing.thousands` and `hundreds` are gone; `maxEntries` is the one limit.
