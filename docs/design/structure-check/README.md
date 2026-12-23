# The structure check

*Status: accepted, 2026-11-30, carried from the template. What catches a miss when a doc or the tree
changes ([workflow §7](../../workflow/changing-docs-and-tree.md)). Built in `tools/repo/src/check/` (Rust), run
by `just check structure`, `just commit` and the `commit-msg` hook; its values in
[settings.yaml](../../conventions/settings.yaml). Built to last ([AGENTS.md rule 11](../../../AGENTS.md)): the
last section says what is fixed and what is a setting.*
*2026-12-19, design-81: the Protects and Planned columns, S-19 to S-31 and the growth of built checks, planned with [tadr-11](../../adr/template/tadr-11-the-template-adapts-itself-a-retro-loop-and-tiered-self.md), [tadr-12](../../adr/template/tadr-12-a-structure-for-huge-long-running-projects.md) and [tadr-13](../../adr/template/tadr-13-two-tracks-of-work-the-standard-build-and-research-with.md).*
*2026-12-22, docs-118: a folder, one file per check; a new check adds a file and a map line.*

## The short answer

One command, `just check structure`, part of `just check`, reads every file in the repo. It prints one
line per problem: the file and line, the check's ID, what is wrong. A failure stops the commit; a
warning is only printed. It reads its numbers and lists from one data file, so changing a convention
never means changing the check's code.

## The checks

Each check has an ID, `S-n`, which is never reused, and its own file. **Protects** names what the check guards; a check
that protects nothing goes ([checks diet](../adaptive/checks.md)). **Level** runs today; **Planned, B1** (design-83) is what
of B1's fail and warn split is not yet in the code ("built" when none is left).

| ID | Checks |
|---|---|
| [S-1](s-1.md) | Folders mapped, root files listed |
| [S-2](s-2.md) | No empty folders |
| [S-3](s-3.md) | File names |
| [S-4](s-4.md) | Doc length |
| [S-5](s-5.md) | Titles, status lines, headers |
| [S-6](s-6.md) | Links resolve |
| [S-7](s-7.md) | Rule and section references |
| [S-8](s-8.md) | Folder maps, generated lists |
| [S-9](s-9.md) | History kept, numbers stable |
| [S-10](s-10.md) | The owner's folder |
| [S-11](s-11.md) | Links to superseded docs |
| [S-12](s-12.md) | Imports between parts |
| [S-13](s-13.md) | Retired words |
| [S-14](s-14.md) | Branch names, records on main |
| [S-15](s-15.md) | The requirements ledger |
| [S-16](s-16.md) | Folder entry count |
| [S-17](s-17.md) | Source file length |
| [S-18](s-18.md) | Flow profile |
| [S-19](s-19.md) | Role files |
| [S-20](s-20.md) | Kind files |
| [S-21](s-21.md) | Area files |
| [S-22](s-22.md) | Lesson tags |
| [S-23](s-23.md) | Folder `AGENTS.md` |
| [S-24](s-24.md) | POC cards |
| [S-25](s-25.md) | No imports from `poc/` |
| [S-26](s-26.md) | The owner gate |
| [S-27](s-27.md) | History chapters |
| [S-28](s-28.md) | Context byte budget |
| [S-29](s-29.md) | Template version |
| [S-30](s-30.md) | Conflict markers |
| [S-31](s-31.md) | A land's lines (planned, not run yet) |

S-7 and S-9 together stop numbering drift: S-9 catches a renumbering when it happens, and S-7 catches
a reference to a number that does not exist.

## The fail and warn split

- **Hard invariants fail**: what an agent must never decide alone (the owner's words and folder, records
  that never change, the review apart from the build). They change only by an ADR the owner accepts.
- **Soft advice warns**: shape, size, names, style. It is relaxed on evidence: the retro's counts, a
  proposed ADR, the owner's yes, a `warnOnly` line or a dated `exceptions` row, never in the task the
  check blocked ([relaxing a check](../adaptive/checks.md)).
- **S-2 stays a fail** (2026-12-19: the owner kept it, question-4,
  msg-20261218-55). The checks diet's "Remove" row for S-2 does not hold; B1 drops only the diff-size
  warning (`maxDiffLines`, not an S-check).

## Planned checks

IDs held for checks the Phase 2 plan builds; one dropped is never reused ([build](../adaptive/build.md)). **None runs yet**, but for the parts marked built; each comes
with its failing and passing tree, then its file takes a built check's shape. A planned check's file says **Built by**.

## How it runs

- **What it reads.** The files and git, never the index's database, so a stale index cannot fool it.
- **Speed.** Under a second; a slower check is a bug.
- **The output.** One line per problem, for example
  `docs/workflow/agents.md:12  S-7  "rule 8" leads to no rule 8`, then the totals. Exit code 1 on any failure.
- **Its tests.** For each check, one small tree that fails it and one that passes, written first.
- **An exception** in the settings names the check, the path, the reason and a date to look again;
  past that date the check fails.

## What is fixed, and what is a setting

| | What | How it changes |
|---|---|---|
| Fixed | Each check's ID and meaning. Fail stops a commit, warn does not. The check reads files, not the database. One line per problem | An ADR the owner accepts |
| Settings | Everything in `settings.yaml`: lengths, root files, skipped folders, the owner's paths, places, names, milestones, statuses, exempt paths, warn-only checks, retired words, imports, exceptions, check profiles by path | One edit, plus a dated clause in [conventions §8](../../conventions/docs.md) |
| Growth | A new check: the next free ID, one above the highest `s-<n>.md` (a planned ID later dropped is never reused), a failing tree first, then a new file `s-<n>.md` and a line in the map above. A new kind of file: a row in the settings, no code. A new top folder: a row in the AGENTS.md map | The change itself, checked like any other |
