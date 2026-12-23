# This repo: what it already has and records that an adaptive template could use

*Read 2026-12-18 by a research agent for D-57,
from the files named at the end. Facts about the repo as read on that date; each row says where.
"Not tested" means read from code or docs only. Options are in
[design/adaptive/](../../design/adaptive/README.md).*

## Extension seams as they stand

| Seam | What is in the repo | Where |
|---|---|---|
| Roles | One file per role `.claude/agents/<role>.md`: name, model, tools, a one-line "read §10" body. The §10 table holds the reading list and also a Model column, so the model sits in two places | `.claude/agents/`, [context.md §10](../../conventions/context.md) |
| Role lookup | `just context <ID> <role>` parses the §10 markdown table. The agent-name to role map is a 4-entry constant (builder to code, reviewer to code review, researcher to research, extractor to extraction); a new agent kind needs a Rust edit | `tools/repo/src/context/role.rs`, `alias.rs` |
| Task states | The list is `tasks.states` in `settings.yaml`. Transitions are string literals in Rust: `"claimed"`, `"open"` in `branch/abandon.rs`, `branch/records.rs`; `"blocked"`, `"done"` in `check/structure/tasks.rs`, `check/requirements/*`; default work type `"feature"` at `branch/mod.rs:143` | [settings.yaml](../../conventions/settings.yaml), `tools/repo/src/` |
| Requirement states | `STATES` and `KINDS` constants in `ledger/mod.rs`, the requirements ledger's, not tasks' | `tools/repo/src/ledger/mod.rs` |
| Milestones, work types, environments | Settings: one new milestone is one line | `settings.yaml` |
| Workflow | Prose plus one fixed path: rule 8, `docs/workflow/*`, and `just start`, `land`, `review` hard-code task, builder, reviewer, coordinator | [workflow](../../workflow/README.md) |
| Hooks | Wired to repo scripts | `.claude/settings.json` |
| Fixed / settings / growth | A closing table in context.md says what is fixed, what is a setting and how growth happens; it covers roles only | [context.md](../../conventions/context.md) |

## The loop as it ran by hand (from the first upstream report)

| Step | What happened | What was manual |
|---|---|---|
| Observe | A project hit failures; the owner wrote a report into `human_review/template-updates/` | A person noticed; no agent mined history |
| Name | The coordinator wrote records/upstream/`<project>.md`: a table of failure, project fix and the template task that takes it, with a "Lessons taken as work" paragraph. The file is per project, project to template only | Prose |
| Decide | Tasks D-50 to D-56 were opened; the owner accepted through `just ask` and ADRs | Already gated |
| Change | Lessons became lines in [agents.md §6](../../workflow/agents.md) "Every brief's lines" ("Each was added after something went wrong"); role rows and agent files followed (D-56) | Hand edit; lines carry no pointer to their cause |
| Evaluate, prune | Nothing | No check that a line still earns its place |

## Signals already recorded

- Requests, tasks (state, `blocked_by`, results), sessions (`## Now`), ADRs, `just branches` (idle claims).
- Review verdicts live in git notes (`refs/notes/review`, `tools/repo/src/branch/review.rs`). A grep found
  no code that indexes them; whether `just find` and `just sql` see them was not tested.
- The structure check's output is printed, not kept: how often each S-n fires is not recorded.
- Firing data for S-17 and the `maxDiffLines` warning was not seen; the owner's report says S-17 forced
  file splits and `maxDiffLines` fires on nearly every task (claimed, owner's report).

## Governance primitives already present

- Agents write ADRs as `proposed`; only the owner accepts.
- `Owner-Approved:` and `Tree-Move:` commit lines.
- `warnOnly` in `settings.yaml` demotes any check to a warning with one line.
- `exceptions` carry a reason and a date to look again; the check fails after the date.
- A growth rule: "a new kind of file: a row in the settings, no code."
- Checks come with "one failing tree, one passing tree, written first"; [principles.md](../../principles.md)
  says a rule with no check is a gap.
- Review is by an agent other than the builder, and only the coordinator lands
  ([tadr-10](../../adr/template/tadr-10-the-reviewer-gives-the-verdict-and-never-lands-the.md)).
- S-4 caps docs at 150 lines.

## The structure checks (as listed in the design doc)

Check ids and one-line meanings are in [structure-check/](../../design/structure-check/README.md): S-1
folders in the map, S-2 empty folders, S-3 names, S-4 doc length, S-5 headers, S-6 links resolve, S-7
`§N` refs, S-8 maps and lists, S-9 records immutable, S-10 owner's folder, S-11 and S-13 warnings, S-12
import table (does nothing when `imports.allowed` is empty), S-14 branch rules, S-15 requirements
ledger, S-16 200 entries per folder, S-17 file length. D-55 point 3 already fixes S-10 judging an
untracked file.

## Mapping the repo onto an event log (process mining)

The case is a task ID; events are claim, commit, review verdict, bounce, land, block; timestamps come
from git and the records. The conformance question is whether work follows `docs/workflow/`.

| Signal | Source in this repo |
|---|---|
| Recurring task kind | Task titles and slugs, milestone, branch type |
| Review bounces | `git notes --ref review show <commit>` (verdict `changes`, repeated themes) |
| Lines every brief needed | Repeated text across briefs and tasks |
| A step done by hand twice | Repeated commands in sessions and `git log` ([agents.md](../../workflow/agents.md) "Scripts over steps") |
| Failures | Upstream failure tables, blocked commits, refused lands |
| A check that always fires | Count of S-n output and warnings (not kept today) |

## Sources and caveats

Files read: `docs/design/structure-check.md`, `docs/principles.md`, `docs/workflow/agents.md`,
`docs/conventions/{context.md,settings.yaml}`, `records/upstream/` (its README and one project's report),
task D-55, `.claude/agents/{builder,reviewer}.md`, `.claude/settings.json`,
`tools/repo/src/{context/alias.rs,context/role.rs,check/owner.rs,branch/review.rs}`. Line numbers and
literals were true on 2026-12-18 and move with the code. Other `tools/repo/src` modules were seen by
grep only.
