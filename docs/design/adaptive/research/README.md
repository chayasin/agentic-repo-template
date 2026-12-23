# Phase 2 research: the POC track, the loop's evidence, long-running projects, a retro by hand

*Status: research, 2026-12-18, tasks D-58 and D-59, asked by the owner in R-20261218-10; the order
after it (R-20261218-11): research, then the contract, then the repo's docs and spec, then the build.
Facts and recommendations, not decisions; [the plan](../README.md) is unchanged until the contract.*

## The short answer

| Question | Finding in one line | File |
|---|---|---|
| How should a project hold research and POCs beside the standard build? | Question and measure first, a fixed time-box, fenced from the product, a kept verdict, rewritten on promotion | [poc-track.md](poc-track.md) |
| Does a self-adapting loop work, in practice? | Yes, with a filter: lessons only from hard signals, as counted items, small deltas; adding every lesson makes agents worse | [loop-evidence.md](loop-evidence.md) |
| What holds a huge project for years? | Owners per area, living vs historical docs, dead-name checks for staleness, versioned template upgrades; the plan has four errors and seven gaps | [long-running.md](long-running.md) |
| Does mining real histories give proposals worth having? | Partly: review notes read by a model gave ten good proposals; most other signals were absent or noise | [retro-poc.md](retro-poc.md) |
| Which format should the tools print to agents? | By shape: flat rows as TSV with a header; objects that share keys as TOON (a small edge, measure first); irregular data and today's text tools as they are; markdown tables for people | [toon-poc.md](toon-poc.md) |

## What the four agree on

- **Hard evidence or nothing.** A lesson, a stale doc, a POC verdict: each must rest on something a
  script or a reviewer can show. ACE, ExpeL and the memory-management study all lose accuracy when every
  experience is kept; the POC retro found keyword counts misleading.
- **Small and countable.** Lessons as items with IDs and counters; POCs as cards with a measure; areas as
  files with an owner. Whole-file rewrites collapse (ACE: 18,282 tokens to 122, below no adaptation).
- **Judge apart from maker**, again: the POC's judge built nothing; the retro builds none of its
  proposals; changes to the reviewer or the retro role wait on the owner.
- **Agent-written always-loaded context costs more and helps less** (AGENTS.md study: +20% cost, no gain).
  Keep the always-loaded set small and written by people or reviewed.

## Decisions these raise for the owner (for the contract)

1. **POC code**: kept in `poc/<id>/` on `main` and pruned at the verdict (recommended), or only on a branch.
2. **POC code and comments**: tadr-3 holds in `poc/` too (recommended, the card carries the why), or not.
3. **A POC's time-box**: wall-clock, sessions (recommended), or tokens.
4. **Retro trigger**: on events (a theme in 2 changes notes; a milestone close; recommended) besides every 20 lands.
5. **Per-folder agent rules**: conventions §8 forbids an `AGENTS.md` per folder; areas would want path-scoped
   rules: generated `.claude/rules/<area>.md` from the area page (recommended), or allow nested AGENTS.md.

## Sources

Each file lists its own, marked documented (page read), claimed (search summary, vendor, abstract) or
own knowledge (not checked).
