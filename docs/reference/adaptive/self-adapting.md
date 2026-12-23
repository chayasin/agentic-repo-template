# Self-improving agent systems: what they learn, store, and how it is gated

*Gathered by a research agent for D-57,
read 2026-12-18. Facts only. Documented (the page or abstract as fetched), claimed (search summary) and
measured (a figure a paper reports about itself) are marked. Options and verdicts are in
[design/adaptive/](../../design/adaptive/README.md).*

## What each system learns, stores, and who gates it

| System | What is learned and stored | Who edits, and how it is gated |
|---|---|---|
| [Reflexion](https://arxiv.org/abs/2303.11366) | Verbal reflections in an episodic memory buffer; no weight updates | The agent, within the run |
| [ExpeL](https://arxiv.org/abs/2308.10144) | Insights distilled in natural language from gathered experience, recalled later | The agent; no gate |
| [Voyager](https://arxiv.org/abs/2305.16291) | Skill library of executable code plus an automatic curriculum; code refined by self-verification | The agent; the environment verifies |
| [Agent Workflow Memory](https://arxiv.org/abs/2409.07429) | Recurring routines induced from past runs, offline or online; paper reports fewer steps, higher success | The agent |
| [Self-Refine](https://arxiv.org/abs/2303.17651) | Draft, critique, revise with one model, inside one task | Within a task, not across tasks |
| [TextGrad](https://arxiv.org/abs/2406.07496) | Natural-language critiques act as gradients that revise prompts and other variables | An objective function |
| [ACE](https://arxiv.org/abs/2510.04618) | Evolving "playbooks" grown by generate, reflect, curate; names two failure modes, brevity bias and context collapse | A curator applies small incremental updates |
| [ADAS](https://arxiv.org/abs/2408.08435), [AFlow](https://arxiv.org/abs/2410.10762), [Gödel Agent](https://arxiv.org/abs/2410.04444) | A meta-agent writes agent or workflow code. ADAS keeps an archive; AFlow searches with MCTS; Gödel Agent rewrites its own logic | The search is scored on benchmarks |
| [Darwin Gödel Machine](https://arxiv.org/abs/2505.22954) | A coding agent edits its own code; each change tested on benchmarks (abstract: SWE-bench 20% to 50%, measured by the authors) | [Sandbox, human oversight, auditable lineage archive that enables rollback](https://arxiv.org/html/2505.22954). The paper warns that changes tuned only for the benchmark may introduce vulnerabilities |
| [Claude Code memory](https://code.claude.com/docs/en/memory) | CLAUDE.md is written by you; auto memory by Claude. At most 200 lines or 25KB of `MEMORY.md` loads. Subagents can keep their own memory | Docs call both "context, not enforced configuration"; enforcement belongs in a PreToolUse hook. Keep files under 200 lines; contradictions are "picked arbitrarily" |
| [Windsurf memories](https://docs.windsurf.com/windsurf/cascade/memories.md) (claimed, search summary) | Auto memories are local to the machine, not committed | Durable team context is meant to be asked into a rule or `AGENTS.md` |
| [Devin Knowledge](https://docs.devin.ai/product-guides/knowledge) | Devin proposes knowledge items from chat feedback, with trigger descriptions. The page says the feature is deprecated, items moving to Skills | The user reviews each suggestion before it is saved |

Cursor's memory feature was not verified and is not listed.

## Patterns that recur

1. **Learn in text, not weights.** Reflexion, ExpeL, ACE keep lessons as text.
2. **Raw, then distilled, then promoted.** Experience becomes an insight, an insight a rule. Devin
   ("review before saving") and Windsurf ("local memory, then ask to write it into a rule") gate the
   last step.
3. **Skills from repeated trajectories.** Voyager and AWM induce them.
4. **Advice versus enforcement.** Claude Code: CLAUDE.md is advice, hooks enforce.
5. **Delta updates by a curator, not rewrites** (ACE), with a size cap per always-loaded file.
6. **Archive, empirical validation, rollback** (DGM, ADAS).
7. **Two eval kinds.** [Regression evals](https://www.anthropic.com/research/demystifying-evals-for-ai-agents)
   should pass nearly 100% and catch drift; capability evals start low, and high-pass ones graduate
   into the regression set (claimed, search summary).
8. **Checks have a lifecycle** in four systems:
   - Kubernetes [Pod Security Admission](https://kubernetes.io/docs/concepts/security/pod-security-admission/):
     enforce, audit and warn modes; audit or warn first is recommended (claimed).
   - SonarQube [Clean as You Code](https://docs.sonarsource.com/sonarqube-server/10.3/user-guide/clean-as-you-code/):
     gates only new code (claimed).
   - Google [Tricorder](https://research.google/pubs/tricorder-building-a-program-analysis-ecosystem/):
     a "not useful" button and a [target rate under 10%](https://lup.lub.lu.se/search/files/91080778/ICSE_SEIP_2021_MEAN_final.pdf) (claimed).
   - Rust [lint levels](https://doc.rust-lang.org/rustc/lints/levels.html): `forbid` cannot be
     overridden by a lower level (claimed).

## Anti-patterns the sources name

- **Auto-writing the always-loaded file.** It grows and contradicts itself. Anthropic's
  [context engineering post](https://anthropic.com/engineering/effective-context-engineering-for-ai-agents)
  argues for the smallest set of high-signal tokens and notes recall falls as context fills (claimed).
- **Rewriting the whole playbook.** ACE names brevity bias and context collapse as the result.
- **Changes tuned to the benchmark.** The DGM paper's own warning (see the table).
- **Local-only memory.** Windsurf memories stay on one machine (claimed); Claude auto memory sits in a
  user folder (documented).
- **Always-on warnings.** Tricorder's under-10% target for "not useful" is the stated bar (claimed).

Not from a source, only the researcher's view of risk: a lesson with no evidence or expiry, a
reflection with no action path, the proposer as approver, mid-task relaxation of a check. They are
design questions for [design/adaptive/](../../design/adaptive/README.md).

## Observing a project's own history

- **Process mining** builds from an event log where each event has a case id, an activity and a
  timestamp ([Wikipedia](https://en.wikipedia.org/wiki/Process_mining); van der Aalst's
  [overview](https://www.vdaalst.rwth-aachen.de/publications/p1329.pdf)). Three jobs: discover the
  real process, check conformance against the documented one, find bottlenecks (claimed).
- **Behavioural code analysis** (Tornhill's [Code Maat](https://www.infoq.com/news/2015/03/code-as-a-crime-scene))
  mines `git log` for hotspots and files that change together (claimed). How this repo's records map
  onto an event log: [this-repo.md](this-repo.md).

## Sources and caveats

- arXiv pages were read as abstracts only. Full text read: only the DGM HTML (first 100,000
  characters), which reports no observed objective hacking in the part read; its appendix was not read.
- Windsurf memories, Tricorder, SonarQube, Kubernetes, Rust lint levels, Code Maat, the evals post and
  the process-mining sources come from search summaries, not full-page reads.
- Not verified: Cursor memory.
