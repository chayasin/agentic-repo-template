# Code conventions for AI-written code: what recent, trusted sources say

*Gathered 2026-11-30 by a research agent, for the owner's request
R-20261130-8:
trusted sources only, published from 2026-03-01, preferably from 2026-06-01. Dates are from the pages
as fetched; rows marked "snippet" were seen in search results only. Measured, policy and opinion are
kept apart. Used by [the workflow under a heavy AI workload](../design/ai-workflow.md) and
Q-2. 2026-11-30: row 12 added from
the owner's request, outside the research window, not read.*

## Sources

| # | Source | Date | Kind |
|---|---|---|---|
| 1 | B. Böckeler (Thoughtworks), [Harness engineering for coding agent users](https://martinfowler.com/articles/harness-engineering.html) | 2026-04-02 | opinion, expert |
| 2 | K. Morris (Thoughtworks), [Humans and Agents in Software Engineering Loops](https://martinfowler.com/articles/exploring-gen-ai/humans-and-agents.html) | 2026-03-04 | opinion |
| 3 | A. Osmani (Google, personal blog), [Agentic Code Review](https://addyosmani.com/blog/agentic-code-review/) | 2026-06-15 | opinion, citing data |
| 4 | Google, [Why Go is an ideal language for AI-assisted software engineering](https://developers.googleblog.com/why-go-is-an-ideal-language-for-ai-assisted-software-engineering/) | 2026-08-11 | org position |
| 5 | Pan et al., [What Makes Comments Help Code Generation?](https://arxiv.org/abs/2609.09242), EMNLP 2026 Findings | 2026-09-08 | measured |
| 6 | Orlanski et al., [SlopCodeBench](https://arxiv.org/abs/2603.24755) | 2026-05-07 (v2) | measured |
| 7 | Zhong et al., [From Human-Centric to Agentic Code Review](https://arxiv.org/abs/2607.13196), 1.02M pull requests | 2026-07-14 | measured |
| 8 | Selvanayagam, Ghaleb, [AI-to-AI Code Reviews of GitHub PRs](https://arxiv.org/abs/2608.21311), ESEM 2026, 248k pull requests | 2026-08-21 | measured |
| 9 | Abdo, Brom, [A Gated Spec-Driven Workflow](https://arxiv.org/abs/2611.05094) | 2026-11-03 | measured, small |
| 10 | [Do Context Files Help Coding Agents?](https://arxiv.org/abs/2607.27250) | 2026-07 (snippet) | measured |
| 11 | S. Willison, [Agentic Engineering Patterns](https://simonwillison.net/guides/agentic-engineering-patterns/) | 2026-03 (snippet) | opinion, expert |
| 12 | Lauren Tan, [All Code Is Slop (Except Mine)](https://www.youtube.com/watch?v=O_zcc6Xl12g), named by the owner as the source of the comment ban (R-20261130-12) | unknown (title only, fetched 2026-11-30) | talk, not read; "SpaceXSI" in its title is not confirmed as an affiliation |

No source in the window ties SpaceX, Tesla, JPL or Power of Ten practice to AI-written code.

## The findings

| Topic | Finding | Kind, source |
|---|---|---|
| Comments | Correct, task-specific comments raised pass@1 by 17.2% for weaker models; comments from a different problem lowered it by 20.8%. About generation, not upkeep | measured, 5 |
| Size and decay | Agent code was 2.3× more verbose and 2.0× more eroded than human code; erosion rose in 77% of runs; quality prompts cut the first bloat by about a third, not the decay | measured, 6 |
| Limits | Agents feel no "disgust at a 300-line function": encode limits in linters and structural tests; a lint message should say how to fix it | opinion, 1 |
| Style | One formatter; one way to write a thing; static types and a fast compiler as the safety net | org position, 4 |
| Tests | Test first, watch it fail; judge tests by mutation testing; read test diffs harder than code diffs, since agents rewrite assertions | opinion, 1, 3, 11 |
| Pull request size | A diff a person can read is a design limit; agent pull requests run about 51% larger | opinion citing data, 3 |
| Review | A second reviewer built differently: 93.4% of issues were caught by exactly one of four tools; review depth by risk, not author; no change without its purpose and test output | opinion citing data, 3 |
| Review quality | Faster AI review did not mean better review | measured, 7 |
| Self-review | An orchestrator judging its own checks was the weak point | measured, 9 |
| Context files | Mixed: generated ones lowered success 0.5 to 2% and raised cost over 20%; keep them short, by hand, gotchas over advice | measured, 10 |
| The human | "On the loop": fix the harness, not each output; someone still owns the merge | opinion, 2, 3 |
