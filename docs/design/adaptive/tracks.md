# Two tracks: the standard build, and research with POCs

*Part of [Phase 2](README.md). Asked by the owner in R-20261218-10; research:
[poc-track](research/poc-track.md). Decision: tadr-13, proposed.*

## The short answer

A project's work runs on two tracks. The **standard build** is today's workflow, unchanged: a task,
a builder, a reviewer, a land, every check. **Research** answers a question; its most important output
is often a **POC**, code that shows whether a solution works. A POC gets a home, a fence and a verdict,
so it is fast to make, safe to leave, and never becomes the product by accident.

| | Standard build | Research | POC |
|---|---|---|---|
| Kind | `feature`, `fix`, `docs` | `research` | `poc` |
| Output | Product code, docs | A write-up in `docs/` with sources | A card, a `run`, results, code until the verdict |
| Where | The product's folders | `docs/reference/`, `docs/design/` | `poc/<id>-<slug>/` |
| Checks | All | Docs checks | Hard rules, card check; code-shape checks off |
| Judged by | Code review | Review of sources and claims | A judge that built nothing reruns it against its measure |
| Ends | Landed | Landed; decisions as proposed ADRs | A verdict: adopted, adapted, dropped, inconclusive |

## The POC

```
poc/
  README.md                 generated: each POC, its question, state, verdict
  poc-59-retro-by-hand/    <task id>-<slug>
    README.md               the card
    run                     one command that reproduces the results
    src/                    the code, removed at the verdict
    inputs/                 fixed inputs, never edited
    results/                the numbers, as data
    attempts/a.md           each attempt: what was tried, the result, why it failed
```

**The card** is a header and seven sections: Question (one sentence), Measure (pass and fail, set
before any code), Appetite (sessions), Tried, Result, Verdict, Rejected ideas. Its format is a contract
([contracts.md](contracts.md)). The question and the measure freeze at the first attempt; changing
either is a dated line the judge reads.

**The `poc` kind's steps** ([registries.md](registries.md)):

1. **Shape**: the card's question, measure, appetite and `expires`; the check fails a card without them.
2. **Attempt**: one builder, or several in parallel worktrees when a machine can check the measure.
3. **Judge**: opus, built nothing: reruns `run`, compares to the measure, checks it did not move,
   writes the verdict.
4. **Land**: as today, the coordinator, one at a time.
5. **Close**: a later commit removes `src/`; the card keeps the commit in `code:`; `just find` still finds it.

**The circuit breaker.** At `expires` a verdict is due; `inconclusive` is allowed. More time is a new POC
with the question reshaped, linking the old one. A card still `running` past `expires` warns.

## The fence

| Rule | In `poc/` |
|---|---|
| Owner's folder, records, branches, names, links | Unchanged, fail |
| Secrets, real user data in inputs or results | Fail |
| Nothing outside `poc/` imports from `poc/` | Fail, S-25 (2026-12-19, design-81: was "an S-12 rule") |
| The card's header and sections | Fail |
| File length, code structure, tests | Off: the measure is the test |
| No code comments | Unchanged (recommended; the owner's rule) |
| Built by `just check` | No; `run` is the judge's |

## Promotion

- **Adopted or adapted**: feature tasks `from: [<poc id>]`, and a proposed ADR if a choice was made. The
  question, the measure, the numbers and the rejected ideas carry over; **the code is rewritten** in the
  product under every check.
- **Tracer mode**, when the open question is how it behaves inside the real system: a `feature` task
  behind a flag, with an expiry and a removal task, under every rule.
- **Dropped**: the card stays, with its rejected ideas, so nobody tries it again blind.

## Research without a POC

Unchanged: the `research` kind writes findings with sources to `docs/reference/` (facts) or
`docs/design/` (status `research`, when it recommends). Several researchers may run in parallel; a
reviewer checks a sample of sources and every number against its data, as D-58's did.
