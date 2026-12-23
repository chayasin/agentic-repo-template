# A retro by hand over three real histories (the POC)

*Part of [Phase 2 research](README.md). Task D-59, R-20261218-10. Read-only over this repo and two other projects, A
and B (B: five checkouts, one history), 2026-12-18. Stage 1 a sonnet miner (Python; in the session's scratchpad, not the repo,
until the contract gives POCs a home); stage 2 an opus retro reading about 130 review notes.*

## The question and the verdict

Does mining a project's history give proposals worth having? **Partly.** The review notes, read by a
model, gave ten proposals, six with evidence from more than one repo or a repeat, none yet in a brief
line or a check. Six of the eight signals in [loop.md](../loop.md) were absent, weak or noise, and
keyword counts misled.

## Measured (stage 1)

| | this repo | project A | project B |
|---|---|---|---|
| Tasks | 59 (54 done) | 63 (30 done) | 80 (38 done) |
| Claim to done, median | 0.3 h | 1.1 h | no claims recorded |
| Review notes | 49 (33 approve, 16 changes) | 82 (47, 35) | 0, reviews were on GitHub |
| Tasks bounced at least once | 13 of 16 | 20 of 27 | — |
| Tasks bounced twice or more | 3 of 16 | 6 of 27 | — |
| Lands; over 400 lines | 52; 22 (42%) | 47; 13 (28%) | 32; 17 (53%) |
| Brief lines citing their evidence | 0 of 12 | 0 of 7 | 1 of 7 |

- **Approve notes are double-counted**: the same note on the head and on the carried commit (33 approve
  notes are 20 verdicts here). The changes notes are not.
- **The 400-line warning predicts nothing**: no review note names size as a cause; big lands that bounced
  were contract and security tasks; the counts include fixtures and generated lists.
- **One bounce is the normal rhythm**: median one in both repos, every first-round note read had a real
  defect; clean tasks were mechanical. Bounce rate is not a usable target.

## What the reviewers caught again and again (stage 2)

| Theme | Tasks | Covered today? |
|---|---|---|
| A. A failure path loses, hangs or stays silent; a guard covers one entry point | 11, both repos | Reviewer list only |
| B. A claim does not match code, data or another doc | 14, both | Reviewer line only |
| C. A builder's addition presented as the owner's decision | 4, project A | No |
| D. A green check that ran nothing | 8, both | No |
| E. A new required setting breaks an older settings file | 2, both | Case by case |
| F. Contract fixtures with no committed generator | 3 in one day, project A | Passed on by hand |
| G. Conflicts on hand-written index rows | 7 mentions | No |
| H. Tests on the clock or the platform | 4, both | Case by case |
| I. A follow-up asked for again and again with no task | 4 notes | No |
| J. Warnings every review dismisses, 10 rising to 17 | 9 notes | No |

Deep security and design findings (nine tasks of project A) cause most multi-round reviews; review exists for
them and the loop should not try to remove them.

## The proposals a retro would make

| # | Change | Tier |
|---|---|---|
| 1 | Builder line: say what happens when each step fails or waits, list every entry a guard covers, test one failure each (A) | 0 |
| 2 | Builder line: each claim names its source; re-read each doc row the change makes stale (B) | 0 |
| 3 | Builder line: "the owner decided" cites the R-; additions marked proposed (C) | 0 |
| 4 | A test loading the oldest settings file; every new field defaulted (E) | 0, 1 for a check |
| 5 | `just check` fails when tests ran 0, a CI tool was skipped, a checker found 0 inputs (D) | 1 |
| 6 | Contracts line: fixtures from a committed generator (F) | 0 |
| 7 | Contract index tables generated, as the ADR index (G) | 1 |
| 8 | Coordinator line: each follow-up a task the same turn, or named dropped (I) | 0 |
| 9 | Warnings new since main shown apart; a rule dismissed in 3 notes is proposed for relaxing (J) | 1 |
| 10 | Builder line: no wall clock, run date or mtime race in tests (H) | 0 |

## What the retro needs and the repos do not keep

1. A structured verdict line: `changes round=2 must=3 should=2`, carried notes marked.
2. Evidence and a look-again date on each brief line.
3. Every repo's verdicts through `just review`; nothing before D-40 here, nothing in project B.
4. `kind:` on tasks, for bounces by kind.
5. The brief kept in the task file.
6. The `Check-Warnings:` land line.
7. Follow-ups written as `→ D-n` or `dropped`.
8. The child repos listed, for the template's own retro across projects.

## What it changes in the loop

- **Trigger on events**, not only every 20 lands: project A made 47 lands in 4 days, and theme F repeated three
  times in one day. A theme seen in two changes notes, or a milestone close, starts a retro.
- **Measure a lesson** by the repeat rate of its own theme over the next 20 reviewed tasks.
- **A model reads; a script counts.** The read cost about 130 notes per retro: a real cost, worth it here.
