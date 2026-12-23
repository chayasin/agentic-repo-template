# Huge, long-running projects: how big projects keep knowledge and take upgrades

*Part of [Phase 2 research](README.md). D-58. Marks: **D** page read, **C** claimed, **K** own knowledge.
Bears on [long-running.md](../long-running.md) (the plan), with the problems listed below: four wrong, seven missing, three over-built.*

## The short answer

The plan's direction holds: areas, stale-by-evidence, a fixed context budget, a recorded template base.
Big projects add what it lacks: **owners and a lifecycle per area**, **living docs apart from historical
ones**, a **dead-name check** as the precise staleness signal, and **step-by-step upgrades**.

## Facts

| Source | Finding | Mark |
|---|---|---|
| [Linux MAINTAINERS](https://www.kernel.org/doc/html/latest/process/maintainers.html) | Entries by files, exclusions, patterns; status Supported … Orphan, Obsolete; a file may match several | D |
| [Chromium OWNERS](https://chromium.googlesource.com/chromium/src/+/HEAD/docs/code_reviews.md) | Owners apply below their folder, parents too; `noparent` rare; team lists reused | D |
| [Kubernetes sigs.yaml](https://raw.githubusercontent.com/kubernetes/community/master/sigs.yaml) | Two levels: SIG, then subproject with its OWNERS; KEPs per SIG, spanning releases | D, C |
| [Rust team repo](https://github.com/rust-lang/team) | Teams as TOML, permissions and site generated, with a check | D |
| [Backstage](https://backstage.io/docs/features/software-catalog/system-model) | Component in a system in a domain | D |
| [PEP 1](https://peps.python.org/pep-0001/), [Rust RFCs](https://github.com/rust-lang/rfcs) | A resolved proposal is historical; the living spec is kept elsewhere; accepted RFCs are not rewritten, a tracking issue follows the build | D |
| [log4brains](https://github.com/thomvaill/log4brains) | ADRs global and per package; immutable but for status | D |
| [GitHub survey 2017](https://opensourcesurvey.org/2017/) | "Incomplete or outdated documentation" met by 93%; 60% rarely or never contribute to docs | D |
| [Tan et al. 2023](https://arxiv.org/abs/2212.01479) | Over a quarter of top projects' docs name deleted code, often for years; regex finds it | C |
| [Software Engineering at Google ch. 10](https://abseil.io/resources/swe-book/html/ch10.html) | "Documents without owners become stale"; freshness dates send reminders; ~90% of the old wiki unviewed | D |
| [g3doc header](https://webrtc.googlesource.com/src/+/refs/heads/main/g3doc/how_to_write_documentation.md) | `freshness: {owner, reviewed: date}` | D |
| [Copier update](https://copier.readthedocs.io/en/stable/updating/) | Three-way update; conflicts as markers or `.rej`; answers file never hand-edited; `check-update` | D |
| Copier pain ([DLS](https://diamondlightsource.github.io/python-copier-template/main/how-to/update-template.html)) | After a long gap, too many conflicts: step one version at a time | C |
| [Nx migrate](https://nx.dev/docs/features/automate-updating-dependencies) | A migration is code, a prompt, or both; an agent applies prompts, one commit each | C |
| [Claude Code memory](https://code.claude.com/docs/en/memory) | Subfolder CLAUDE.md loads on demand; `.claude/rules/*.md` with `paths:` load when a match is touched; conflicts picked arbitrarily | D |
| [AGENTS.md study](https://arxiv.org/abs/2602.11988) | LLM-written context files hurt, +20% cost | C |
| [Stripe Minions](https://stripe.dev/blog/minions-stripes-one-shot-end-to-end-coding-agents-part-2) | Rules scoped to folders, loaded as the agent moves; global rules sparing | C |
| [Sourcegraph](https://sourcegraph.com/blog/why-coding-agents-fail-large-codebases), [Chroma](https://trychroma.com/research/context-rot) | Grep-only agents struggle past ~400K lines; accuracy falls as context grows (vendors) | D, C |

Google, Meta and Shopify publish nothing found on agent context in their monorepos.

## Problems in the plan

**Wrong**

1. Nested `AGENTS.md` contradicts [conventions §8](../../../conventions/docs.md): no AGENTS.md per folder.
2. "No path in two areas" is too strict: shared libraries and concerns (security, i18n) have no single path.
3. Track letters clash: `R` requests, `S` checks, `Q`, `RQ`, `L` taken; a POC track wants a letter; "takes
   the milestone's track" brings the milestone back as the letter's source; track and `kind:` overlap.
4. Stale-by-churn counts from the status date, which a confirming review never moves: flagged forever.

**Missing**

5. **Living vs historical**: at a milestone's close its design docs become historical, linked from the
   chapter; only area pages, architecture, contracts and conventions are kept fresh.
6. **Area owner and lifecycle**: `owner:`, `status: active|orphan|retired`, `aliases:` on split or rename.
7. **Work across milestones**: a requirement (`rq-n`) is the thread; tasks link by `from:`.
8. **Dead names**: a path or symbol a living doc names that the index no longer finds.
9. **Upgrades**: one version at a time; a commit per migration; three-way merge of core files;
   conflict markers refused; `applied:` list; a deleted core file stays deleted; a "behind" warning;
   tags and a changelog on the template.
10. **The budget as a set**: the SessionStart hook prints all of status.md; cap the whole loaded set in bytes.
11. **Chapters for long milestones**: also every `adapt.chapterDays`.

**Over-built**: `reviewer:` on an area (the model's second home); four fixed tracks (letters can come
from kinds); the roadmap split (already S-4).

## Risks

Areas drift from the code (warn on code in no area); stale lists nobody reads (dead names first, churn
threshold from real history); chapters written fluently and wrong (cite IDs, review them); upgrades after
a long gap; a wrong letter is forever; generated status output growing past the budget. Evidence is thin
in places: vendors, abstracts.
