# Steps 2 to 5 as tasks, in order

*Part of [Phase 2](README.md). Each row becomes one task by `just task M1 "<title>" --kind <kind>` once the owner
accepts this plan; `blocked_by` follows the "Waits on" column.*

## The short answer

About twenty tasks in five steps, three builders at once (`maxBuilders`). Contracts and docs are small
and parallel; the Rust is where the time goes. The checks diet comes first in the build, so the loop
never learns around false alarms.

```mermaid
flowchart LR
  C1[C1 role kind area] --> C2[C2 POC, task, ADR] & C3[C3 loop formats] --> S[3 docs and spec]
  C1 --> C4[C4 years formats] --> S
  C1 --> C5[C5 request, folder AGENTS.md] --> S
  S --> B1[B1 checks diet] --> B2[B2 registries] --> B3[B3 formats checked]
  B2 --> B4[B4 gate] & B5[B5 POC fence] & B6[B6 loop plumbing] & B7[B7 areas]
  B7 --> B8[B8 years]
  B3 & B4 & B5 & B6 & B8 --> P[5 prove, publish]
```

## 2. Contracts

| Task | Contracts ([list](contracts.md)) | Role | Waits on |
|---|---|---|---|
| C1 | 1 role, 2 kind, 3 area | contracts, opus | the owner accepts this plan |
| C2 | 4 POC card, 6 task header, 7 ADR header | contracts | C1 |
| C3 | 5 lesson, 8 verdict line, 9 commit lines | contracts | C1 |
| C4 | 10 doc status, 11 chapter, 12 migration, 13 settings | contracts | C1 |
| C5 | 14 request recorded by hook or hand, 15 folder AGENTS.md | contracts | C1 |

## 3. Docs and spec

| Task | What | Waits on |
|---|---|---|
| S1 | tadr-11, tadr-12, tadr-13 revised to the contracts; the owner accepts | C1–C5 |
| S2 | The role files written (`docs/roles/`), the brief lines moved into them with evidence; conventions §10 becomes a link | S1 |
| S3 | The kind files: `feature`, `fix`, `docs`, `research`, `poc`, `retro`, `upgrade`; the POC workflow doc; `docs/workflow/retro.md` (the procedure) | S1 |
| S4 | Conventions §8: the dated clause for an `AGENTS.md` per folder (decision 6). `structure-check.md`: a Protects column, the new rules (S-18 on), the fail and warn split; AGENTS.md map rows (`poc/`, `docs/roles/`, `docs/areas/`, `docs/history/`) | S1 |

## 4. Build

Each with its failing and passing tree first, as every check today.

| Task | What | Waits on |
|---|---|---|
| B1 | **Checks diet**: the list in [checks.md](checks.md); remove the diff-size warning and S-2 (2026-12-19, design-81: the owner keeps S-2 (question-4, msg-20261218-55); the diet drops only the diff-size warning) | S4 |
| B2 | **Registries**: `role.rs` reads role files, `alias.rs` goes, kinds read by `task`, `start`, `next`; letter from kind; `like` states; the §10 table and `.claude/agents/` generated; **the index**: role, kind and area files indexed (`files.kind` from `places`), nested header keys stored with `idx`, the contracts' views created, a test that indexes the fixtures | B1 |
| B3 | **Formats checked**: the structure check validates role, kind, area, card, lesson headers against the schemas (2026-12-19, design-85: also the task rules, a `parent` of kind `goal`, `## Follow-ups` items ending in a task ID or `dropped`, a kind's sections in a task opened from `tasks.sectionsFrom`; the request rules, an ID's day its file's, a day's counters without gap; an ADR's successor `accepted` and amending it) | B2 |
| B4 | **The gate**: owner-gated paths; `Owner-Approved:` names a hook-captured message dated before the commit; Tier 0 diff cap; a branch that relaxes a check does not change what it judged; a role file's reviewer is not that role | B2 |
| B5 | **The POC fence**: the import rule as its own check (S-12 is off while `imports.allowed` is empty), the card check, the expiry warning, the path profile, `poc/README.md` generated once a card exists (never in a fresh copy) | B2 |
| B6 | **Loop plumbing**: proposed by the [format POC](research/toon-poc.md), `just sql` prints TSV with a header line by default, JSON lines by a flag; `Check-Warnings:` on lands; the structured verdict line; review notes in the index; the lessons list with counts; "Retro due" (group end, theme repeat, planned point) and "Adapted since" in status. 2026-12-19, design-88: built; a theme repeat and the lessons' counts are `just sql`, not `status.md` (notes change with each review, and are not in every clone); S-31 not built | B2 |
| B7 | **Areas**: `area:` in task and ADR; `just context` adds the area's docs and the folder's AGENTS.md; each folder AGENTS.md has its one-line CLAUDE.md; code in no area warns | B2 |
| B8 | **Years**: dead names in living docs; the stale list; ADRs in force by area; the always-loaded budget in bytes; `template:` recorded and a "behind" warning; conflict markers and `.rej` files refused; chapters checked, S-27 (2026-12-19, design-81: the chapter contract's check, placed here). 2026-12-19, design-90: built; S-27 to S-30, `just stale`, "In force by area" in the ADR list once an area exists; not built: S-9's historical-doc rule, the `reviewed`-only clause rule, the status generator capping itself | B7 |

## Beside the contracts

| Task | What | Waits on |
|---|---|---|
| D-62 | POC: what the tools print to agents (`just context`, `sql`, `find`) as JSON lines, TOON and a markdown table: tokens, and agents' answers from each | none |

## 5. Prove and publish

| Task | What | Waits on |
|---|---|---|
| P1 | The first POC under the contract: D-59's miner as `poc/d-59-retro-by-hand/`, with its card and verdict | B5 |
| P2 | A real retro on this repo's history, through the `retro` kind, its proposals landed by the tiers | B6 |
| P3 | A project takes the update: `docs/migrations/0.2.md`, applied to another project, conflicts counted; and a fresh copy grows from the seed, each organ appearing only at its trigger ([seed](seed.md)) | B8 |
| P4 | Publish to the public template, with a tag and a changelog (the template releases by tag from now on) | P1–P3 |

## Risks to the order

- **B2 is the bottleneck**: every later build waits on it. It is cut into reviewable pieces, roles first.
- **The retro is only as good as review notes**; projects without `just review` give it little.
- **"No new commands" may not hold for replay** (the loop's high-stakes check); if it needs one, that is a
  Tier 1 proposal of its own.
