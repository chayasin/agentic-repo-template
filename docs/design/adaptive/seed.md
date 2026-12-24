# A seed, not a tree: the genome, what grows, what the environment sets

*Part of [Phase 2](README.md), its guiding idea, asked by the owner in R-20261218-19: build
not a finished tree but a seed, which a user grows in any environment, still carrying the standards,
techniques and good workflow set in it.*

## The short answer

The template ships **a genome, not an organism**. A fresh copy holds three things: the **invariants**
that every project carries forever, the **growth rules** by which it makes new parts, and the **formats**
(the contracts) every new part must fit. Everything else (areas, chapters, specialised agents, POCs,
per-folder rules, extra kinds) is **dormant**: it is not in the copy, and it grows when the project's own
work triggers it, by the growth rules, carrying the invariants. Two projects from one seed look different
and behave alike.

## The genome

| Layer | What | Changes by |
|---|---|---|
| **Invariants** | The principles; the owner's folder; records never rewritten; files are the truth; judge apart from maker ([tadr-10](../../adr/template/tadr-10-the-reviewer-gives-the-verdict-and-never-lands-the.md)); contracts first; no code comments; nothing outside the repo | Only the owner, by an accepted ADR (Tier 2) |
| **Growth rules** | One file per item, found by folder; a new kind of file is a contract first; the retro; the POC track; scripts over steps. The tier table itself is an invariant | The owner (Tier 1); the tier table, Tier 2 |
| **Formats** | The contracts: role, kind, area, card, lesson tag, verdict line, commit lines, settings | A contract change ([workflow §4](../../workflow/checks-and-done.md#4-changing-a-contract)) |
| **Starter cells** | The roles and kinds every project needs on day one: builder, reviewer, coordinator, researcher, retro; `feature`, `fix`, `docs`, `research`, `poc`, `retro`, `upgrade` | By the tiers ([self-change](self-change.md)): the reviewer, coordinator and retro roles and every kind file are Tier 1; the other roles' lines Tier 0 |

## What grows, and what wakes it

Nothing below is in a fresh copy as a folder or file. Each grows the first time its trigger fires, made
by an agent following the growth rules, reviewed like any change.

| Grows | Wakes when | Made by |
|---|---|---|
| `poc/` and its first card | The first `poc` task | The `poc` kind's shape step |
| A new kind of the project's own | The retro sees a recurring kind of work in two tasks, or a task names a kind that has no file | A Tier 1 proposal |
| A specialised role | A theme the retro finds in one area or kind, twice | Tier 0 (a role for an existing kind) or Tier 1 |
| A lesson on a line | A hard signal in two tasks | The retro, Tier 0 |
| `docs/areas/` and an area | The owner names one, or the retro finds one theme twice in tasks that touch one folder of the code | Tier 1 |
| A folder's `AGENTS.md` | The retro finds a lesson whose evidence is all in one area's paths | Tier 1, as any AGENTS.md line ([self-change](self-change.md)) |
| `docs/history/` and a chapter | The first milestone group or milestone closes | The retro |
| The stale list | The first living doc names code | `just stale`, printed, never a file (2026-12-19, design-90) |
| A migration | The template releases a new version | The template's maintainers; `docs/migrations/` is in the template's repo; a copy GitHub makes carries it, and may delete it (docs-141) |

## What the environment sets

The stack, ports, milestones and their groups, the agent tools in use (Claude Code, Cursor, Codex), the
machine, the team's size, the scale. All are settings or the project's own files; none touches the genome.

## The seed test, for every phase 2 item

1. **Is it a gene or an organ?** A gene (a rule, a format, a trigger) ships. An organ (a folder, a file
   with content) does not: it grows.
2. **Does it carry the invariants when it grows?** Its format is a contract the check holds.
3. **Does it work in any environment?** Tool-neutral (AGENTS.md first, Claude files generated), any stack.
4. **Can the project's own retro change it** without touching the genome?

## What it changes in the plan

- **Proposed, waiting on the owner: keep S-2 (no empty folder).** It is the seed rule in check form: a
  planned folder is a row in the map, and a folder appears with its first file. The owner accepted the
  checks list with S-2 removed (R-20261218-16); [checks.md](checks.md) stands until the owner answers the
  question filed for it. 2026-12-19, design-81: answered keep (question-4, msg-20261218-55).
- **The template ships starter cells only**: `retro`, `upgrade`, `poc` ship as kind files, with the
  `retro` role (genes: the growth rules need them), but no `poc/`, `docs/areas/`, `docs/history/` folder
  exists until it grows; generated maps such as `poc/README.md` are written only once their folder has a file.
- **Prove on a fresh copy** ([build.md](build.md#5-prove-and-publish)): P3 also grows a project from the
  seed and checks that each organ appeared only at its trigger.
