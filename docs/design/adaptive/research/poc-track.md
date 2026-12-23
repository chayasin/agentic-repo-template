# The research and POC track, beside the standard build

*Part of [Phase 2 research](README.md). D-58, R-20261218-10. Marks: **D** page read, **C** claimed
(secondary or vendor), **K** own knowledge.*

## The short answer

A project's work is two tracks: the **standard build** (the stack, the workflow, every check) and
**research**, whose core is the POC of a solution. Every practice studied agrees on five points:
state the question and its measure first; fix the time, not the scope; fence the experiment from the
product; end with a kept verdict, failures too; on success, rewrite it in the product, unless it was
built as product code from day one (a tracer bullet).

## Facts

| Practice | What it does | Mark |
|---|---|---|
| XP spike ([Shore](https://www.jamesshore.com/v2/books/aoad2/spike_solutions)) | A small code experiment to answer one question, usually under a day, then discarded; a walking skeleton is production code instead | D |
| [Pragmatic Programmer](https://www.artima.com/articles/tracer-bullets-and-prototypes) | "Prototypes are designed to be thrown away"; tracer code is kept and grown | D |
| [Prototype pitfall](https://blog.codinghorror.com/the-prototype-pitfall/), [Wikipedia](https://en.wikipedia.org/wiki/Software_prototyping) | Prototypes get kept and shipped; people grow attached; limited prototypes become poor products | C, D |
| [Shape Up](https://basecamp.com/shapeup/1.2-chapter-03) | Appetite: fixed time, variable scope; a [circuit breaker](https://basecamp.com/shapeup/2.2-chapter-08): no automatic extension, reshape and bet again | D |
| Set-based design ([MIT SMR](https://sloanreview.mit.edu/article/toyotas-principles-of-setbased-concurrent-engineering)) | Several options kept open, weak ones dropped early | C |
| [Amazon PR/FAQ](https://www.workingbackwards.com/concepts/working-backwards-pr-faq-process) | Written before building; ends in go or no-go; "a funnel, not a tunnel" | D |
| [Google design docs](https://www.industrialempathy.com/posts/design-docs-at-google/) | "I tried it out and it works" is a top argument; docs link prototypes | D |
| [PEP 1](https://peps.python.org/pep-0001/) | Implementation before Final; Rejected Ideas section; rejected PEPs kept | D |
| [Rust lang experiments](https://lang-team.rust-lang.org/how_to/experiment.html) | Feature gate before an RFC, a champion; a failed one is written up and removed "so they don't accumulate" | D |
| [Go x/exp](https://pkg.go.dev/golang.org/x/exp) | No compatibility promise; may be promoted or disappear | D |
| [LLVM](https://llvm.org/docs/DeveloperPolicy.html) | Experimental targets not built by default; official after 3 months stable, tests, bots | D |
| [Chromium flag expiry](https://chromium.googlesource.com/chromium/src/+/main/docs/flag_expiry.md), [feature toggles](https://martinfowler.com/articles/feature-toggles.html) | Every flag expires; removal task added with the flag; time bombs fail a test | D |
| Kubernetes [KEP](https://github.com/kubernetes/enhancements/blob/master/keps/NNNN-kep-template/README.md) | Graduation criteria required; alpha, beta, GA | D, K |
| [cookiecutter-data-science](https://cookiecutter-data-science.drivendata.org/opinions/), [MLflow](https://mlflow.org/docs/latest/ml/tracking/) | Notebooks explore, source repeats; raw data immutable; each run's parameters, metrics, code version kept | D |
| Knight Capital 2012 ([write-up](https://specbranch.com/posts/knight-capital/)) | Dead test code revived by a reused flag: about $440M in 45 minutes | C |
| [Anthropic multi-agent research](https://www.anthropic.com/engineering/multi-agent-research-system) | Parallel subagents +90.2% on its eval at ~15x tokens; outputs to files; start evals with ~20 cases | C |
| [Long-running harnesses](https://www.anthropic.com/engineering/effective-harnesses-for-long-running-agents) | Feature list in JSON the agent may only flip; "unacceptable to remove or edit tests" | C |
| [Repeated sampling](https://arxiv.org/abs/2407.21787) | SWE-bench Lite 15.9% at 1 sample, 56% at 250, only with an automatic checker; votes plateau | D |
| [Claude Code](https://code.claude.com/docs/en/best-practices), [SWE-agent](https://swe-agent.com/latest/usage/trajectories/) | A worktree per parallel session; a fresh reviewer helps; trajectories kept per run | D |

## Anti-patterns

The prototype that becomes the product; dead experiment paths left in it; no measure before code;
the measure changed mid-POC (an agent editing its tests); no time-box; failures not recorded, so tried
again; scratch code as the only record; flags with no expiry; best-of-n with no checker.

## Options

| | Option | Cost | Risk |
|---|---|---|---|
| A | Docs only, code in scratch (today) | none | Nothing to rerun; D-59 had nowhere to live |
| B | Code on a `poc/` branch; card and results land | low | The index cannot see the code |
| C | **`poc/<id>/` on `main`**, relaxed checks by path, an import fence, code pruned at the verdict | medium | A wrong path scope leaks relaxed rules |
| D | A separate incubator repo | high | Breaks "nothing lives outside the repo" |

Any option sits with **tracer mode**: a normal `feature` task, behind a flag with an expiry and a
removal task, when the open question is how it behaves inside the real system.

## Recommended: C with tracer mode

- **Layout**: `poc/README.md` (generated), `poc/<id>-<slug>/` with `README.md` (the card), `run` (one
  command reproducing the numbers), `src/`, `inputs/` (never edited), `results/` (data), `attempts/<a>.md`.
- **Card header**: `task`, `state: running|adopted|adapted|dropped|inconclusive`, `appetite`, `expires`,
  `measure`, `code: <sha>`, `promotes: [...]`. Sections: Question, Measure (frozen at the first attempt;
  a change is a dated line), Appetite, Tried, Result, Verdict, Rejected ideas.
- **Kind `poc`**: shape (question, measure, appetite) → attempt (one builder, or N in parallel only
  when a machine checks the measure) → **judge** (opus, built nothing: reruns `run`, compares to the
  measure, checks it was not moved) → land → close (`src/` pruned, `code:` records the SHA).
- **Checks in `poc/`**: hard rules unchanged (owner folder, records, branches, names, links, secrets,
  no real user data); a card header check; `running` past `expires` warns; S-17, code structure and
  tests off; nothing outside `poc/` imports it (S-12); not built by `just check`.
- **Promotion**: `adopted` → feature tasks `from: [<poc>]`, a proposed ADR if a choice was made; the code
  is rewritten under every check; a `dropped` card stays, with its rejected ideas, and no code.

## Gaps

OpenHands not studied; the XP page's certificate failed (quoted from a mirror); Knight figures differ by source.
