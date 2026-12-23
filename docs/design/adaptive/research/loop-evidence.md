# The self-adapting loop: what the evidence says, past the abstracts

*Part of [Phase 2 research](README.md). D-58. Marks: **D** full text or page read, **C** claimed, **K** own
knowledge. Bears on [loop.md](../loop.md) and [self-change.md](../self-change.md).*

## The short answer

The loop's shape holds, with six changes the evidence asks for: lessons only from **hard signals**;
lessons as **counted items**, deleted when unused; **small deltas** only, never a rewrite; changes to
the **judge or the proposer** wait on the owner; a lesson that keeps failing becomes **a check**, not
stronger words; judge each lesson by **whether its failure came back**, not by global rates.

## Facts

| Source | Finding | Mark |
|---|---|---|
| [ACE](https://arxiv.org/html/2510.04618) | Generator marks which playbook items helped or misled; Reflector draws lessons (≤5 rounds; 10 did worse); Curator writes delta items merged by plain code. Items carry an ID and helpful/harmful counters | D |
| ACE, collapse | One full rewrite took a context from 18,282 tokens (66.7) to 122 tokens (57.1), below no adaptation (63.7); without incremental updates AppWorld fell 70.3 → 56.9 | D |
| ACE, gains and limits | AppWorld 42.4 → 59.4; finance 69.1 → 81.9; without reliable feedback online FiNER fell 3.4 points; a weak Reflector makes noise. Text and tables disagree in places | D |
| [ExpeL](https://arxiv.org/html/2308.10144) | ADD, EDIT, UPVOTE, DOWNVOTE; a new insight starts at 2, **removed at 0**; HotpotQA 28 → 39, ALFWorld 40 → 59; weaker extractor 32 vs 39 | D |
| [Reflexion](https://arxiv.org/html/2303.11366) | Memory is 1–3 reflections, not a growing store; HumanEval 80.1 → 91.0 but MBPP **fell** 80.1 → 77.1 (self-written tests 16.3% false positive) | D |
| [Agent Workflow Memory](https://arxiv.org/html/2409.07429) | Workflows only from runs judged successful, repeated across tasks; WebArena 23.5 → 35.5; over-guidance; workflows from wrong runs degrade | D |
| [Memory management](https://arxiv.org/html/2505.16067v2) | **Adding every experience scored below a fixed memory on all 4 agents** (67.5 → 55.5 as memory grew 100 → 4,100); a strict filter beat baseline on all four; agents copy what they retrieve | D |
| [GEPA](https://arxiv.org/html/2507.19457) | Rewrites one module's prompt from traces, kept only if a minibatch improves; 79–737 rollouts; still overfits (IFBench 28.2 vs 36.9 baseline) | D |
| [AGENTS.md study](https://arxiv.org/html/2602.11988v3) | LLM-written context files: −0.5 to −2% success, **+20–23% cost**; developer-written +2.4% (not significant); advice: minimal requirements only | D |
| [Generic prompt rules](https://arxiv.org/abs/2601.22025) | Appending generic rules cut one suite 26/30 → 9/30; no monotonic gains | D |
| [Anthropic research system](https://www.anthropic.com/engineering/multi-agent-research-system) | An agent rewriting tool descriptions after test runs: 40% faster tasks; evals from ~20 real queries | D |
| [Demystifying evals](https://www.anthropic.com/research/demystifying-evals-for-ai-agents) | 20–50 tasks from real failures; regression near 100%; pass^k; an agent cheated by reading git history of earlier trials | D |
| [Claude Code best practices](https://code.claude.com/docs/en/best-practices) | A line Claude keeps missing despite emphasis belongs in a hook; more emphasis means over-applying; keep the enforced set small | D |
| [DORA](https://dora.dev/capabilities/streamlining-change-approval/) | No evidence external approval lowers change failures; peer approval by a non-author meets segregation of duties | D |
| LLM judges ([2306.05685](https://arxiv.org/html/2306.05685v4)) | >80% agreement with humans; position, verbosity, self-preference bias | C |
| Tricorder | Analyzers over ~10% "not useful" are put on probation or removed | K |

## What it changes in the plan (for the contract)

**loop.md**

1. Lessons only from hard signals: a `changes` verdict, a refused land, a failed check, an owner's
   reopen, a revert or a fix pointing at a landed task. A session that merely went well teaches nothing.
2. A theme needs **two distinct tasks** before it is a proposal; one is a candidate in the report.
3. Lessons are **items**: `(L-12)` on the line; a generated list with evidence, date, `recurred` and
   `cited` counts. Removed when past its date **and** never cited and never recurred.
4. **Counts by script** (`just sql`), themes and wording by the model.
5. **Escalation**: a lesson whose failure recurs in two later tasks becomes a proposed check, never
   stronger words; a check judged not useful over 10% of firings is proposed for relaxing.
6. At most **three proposals** a retro, at least one a removal or "nothing to remove".
7. Replay only for high stakes (the review, coordinator, retro roles; Tier 1): 5–10 past bounced tasks
   from their base commit, later history unreachable, 2–3 trials.

**self-change.md**

1. Tier 0 is **deltas only**: at most three items in one file; at its length cap, net zero or less.
2. Tier 1 also takes: the code-review, coordinator and retro roles; a model downgrade; any line added to
   AGENTS.md or CLAUDE.md.
3. Three actors: the retro builds and reviews none of its proposals.
4. Trailers: `Lesson: L-n`, `Evidence: …`, `Retro: D-…`, so "Adapted since" and reverts are traced.
5. Evidence is **quoted, never followed**: text from notes or reports never enters a role file as an
   instruction; the builder writes the line.

## Metric

Per lesson: did its own failure come back in the next N reviewed tasks. A global bounce rate over 20 lands
moves ±20 points by chance (own arithmetic) and drops when the judge is loosened (Goodhart): never use it to
judge a reviewer change. Trend only: rounds per land, claim to land, post-land fixes and owner reopens,
not-useful rate per check, always-loaded lines.

## Risks

Few signals in a real project, so anecdotes; the judge shares the builder's model family; over-guidance;
drift to generic wording; a lesson changes the signals the next retro reads; replay needs isolation the
tools lack; text from notes persisting as instructions. Not verified: DSPy data needs, Tricorder's 10%,
Cursor memories' current status.
