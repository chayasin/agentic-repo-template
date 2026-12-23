# Phase 2: the adaptive template, two tracks, and projects that last for years

*Status: proposed, 2026-12-18, task D-57, revised by D-60 after the research of D-58 and D-59; asked by
the owner in R-20261218-3 to R-20261218-6, R-20261218-9, R-20261218-10 and R-20261218-12. Research:
[research/](research/README.md), [reference/adaptive](../../reference/adaptive/README.md). Decisions:
tadr-11, tadr-12, tadr-13, all proposed.*

## The short answer

**A seed, not a tree** (the owner, R-20261218-19): the template ships a genome (invariants, growth
rules, formats) and the project grows the rest when its own work calls for it, carrying the same genes
([seed.md](seed.md)). Phase 2 makes the template do three things it does not do today:

1. **Two tracks of work.** The **standard build** (the stack, the workflow, every check), and
   **research with POCs**: a question and its measure first, a time-box, code fenced in `poc/`, a judge
   that built nothing, a kept verdict, and a rewrite when it is adopted ([tracks.md](tracks.md)).
2. **It adapts itself.** A retro reads the history, proposes small changes with evidence, and the owner
   gates them by tier ([loop.md](loop.md), [self-change.md](self-change.md), [checks.md](checks.md)).
3. **It lasts for years.** Areas with owners, living docs apart from historical ones, chapters, and
   template upgrades taken one version at a time ([long-running.md](long-running.md)).

All three rest on one change: **roles, kinds, areas, POCs and lessons are one file each**, with a
format the checks hold ([registries.md](registries.md)).

## The order (the owner, R-20261218-11)

```mermaid
flowchart LR
  R[1 research: done] --> C[2 contracts] --> D[3 docs and spec] --> B[4 build] --> P[5 prove on a project]
```

| Step | What | Where | State |
|---|---|---|---|
| 1 Research | The POC track, the loop's evidence, long-running projects, a retro by hand | [research/](research/README.md) | done, D-58, D-59 |
| 2 Contracts | Every new file format and header field: doc, JSON Schema, valid and invalid fixtures | [contracts.md](contracts.md) | next, after the owner accepts this plan |
| 3 Docs and spec | Workflow, conventions and the check's rules rewritten to the contracts; the ADRs accepted | [build.md](build.md#3-docs-and-spec) | after 2 |
| 4 Build | The tools read the files; the checks change; tests from the fixtures | [build.md](build.md#4-build) | after 3 |
| 5 Prove | A retro and a POC run for real on one project; then publish | [build.md](build.md#5-prove-and-publish) | after 4 |

## The parts

| Part | What it settles |
|---|---|
| [seed.md](seed.md) | The guiding idea: the genome, what grows and what wakes it, the seed test for every item |
| [tracks.md](tracks.md) | The two tracks; the `poc/` folder, the card, the `poc` kind, its checks, promotion |
| [registries.md](registries.md) | Roles, kinds, areas as files; the task's letter from its kind; states |
| [loop.md](loop.md) | The retro: hard signals, lessons as counted items, triggers, the metric |
| [self-change.md](self-change.md) | Tiers 0, 1, 2; deltas only; owner-gated paths, verified |
| [checks.md](checks.md) | Each check names what it protects; keep, relax, remove |
| [long-running.md](long-running.md) | Areas, living and historical docs, chapters, upgrades, the context budget |
| [contracts.md](contracts.md) | The formats to write first, one contract each |
| [build.md](build.md) | Steps 3 to 5 as tasks, in order, with what each waits on |

## What stays fixed

The principles; the owner's folder (S-10); records never rewritten; the reviewer never builds or lands
([tadr-10](../../adr/template/tadr-10-the-reviewer-gives-the-verdict-and-never-lands-the.md)); nothing lives outside
the repo; the tier table. Agents may propose a change to these, never make one. No new commands: new
flags, settings and file kinds only.

## What the owner decided

Answered in the owner's interview, 2026-12-18 (R-20261218-13 to R-20261218-16):

| # | Decision | The owner's answer |
|---|---|---|
| 1 | tadr-11, tadr-12, tadr-13 | Accepted **after the contracts**, in step 3; until then proposed |
| 2 | Where POC code lives | `poc/<id>/` on `main`, pruned at the verdict |
| 3 | Comments in POC code | No, as everywhere; "the POC needs to be documented properly": the card and its docs carry the why |
| 4 | A POC's time-box | Sessions |
| 5 | When the retro runs | At the end of each **milestone group**; when a theme repeats; and at points the **coordinator judges** when planning the milestone, by the lands' size and number, never a fixed count ([loop](loop.md#the-retro)) |
| 6 | Agent rules per area | **An `AGENTS.md` per folder**: conventions §8 changes, with a dated clause ([long-running](long-running.md#1-areas)) |
| 7 | Tier 0 without the owner | Yes, seen afterwards in `status.md` |
| 8 | A role's file | `docs/roles/`, `.claude/agents/` generated |
| 9 | The checks list | Accepted as in [checks.md](checks.md#the-list) |
