# A proof of concept — the research track's code

*Part of [Workflow — how work moves from an idea to `main`](README.md), §12. Status: accepted,
2026-12-19, design-80, from [tadr-13](../adr/template/tadr-13-two-tracks-of-work-the-standard-build-and-research-with.md);
the design: [tracks](../design/adaptive/tracks.md); the card's format: [POC card](../../tools/repo/docs/contracts/repo/poc.md);
the steps: the [`poc` kind](kinds/poc.md). 2026-12-19, design-87: the fence, the card check, the expiry warning and `poc/README.md` built (B5).*

## 12. A POC, step by step

A POC answers one question with code that may be thrown away. It is chosen when the answer needs code
to run; a question that sources can answer is a `research` task ([kind](kinds/research.md)), and
product code is a `feat` task. The card, its folder and its fields are the contract's; this page says
who does what, in order.

| Step | Who | What | Done when |
|---|---|---|---|
| 1. Open | The coordinator | `just task <milestone> "<question>" --kind poc`, then `just start` | The task is claimed, its worktree made |
| 2. Shape | The researcher | Writes the card's question, measure, appetite and `expires` before any code | `just check` passes |
| 3. Attempt | One builder, or several in their own worktrees when a machine checks the measure | Code in `src/`, the `run` command, `results/`, one `attempts/<a>.md` each | `just check` passes; `run` reproduces `results/` |
| 4. Judge | The [judge](../roles/judge.md), on opus, having built nothing | Reruns `run`, reads the measure and any dated change to it, writes the verdict and `promotes` | `just review` gives its verdict |
| 5. Land | The coordinator | As every task, one at a time ([§10](branches.md)) | `just land` closes the task |
| 6. Close | A later task, any kind | Removes `src/`; the card's `code:` keeps the last commit that had it | `just find` still finds the card |

The card's question and measure freeze at the first attempt (step 3). A change after that is a dated
line the judge reads ([POC card](../../tools/repo/docs/contracts/repo/poc.md#the-header)); it is never a silent edit.

## The time box

The appetite is in sessions; `expires` is the day a verdict is due. At that day the judge gives one,
and `inconclusive` is a verdict. More time is a new POC, its question reshaped, named in the old
card's `promotes`. A card still `running` after `expires` warns.

## The fence

Code in `poc/` may skip the code-shape checks, never the hard rules: the table is in
[tracks](../design/adaptive/tracks.md#the-fence). Nothing outside `poc/` imports from it (S-25). The
profile that turns the checks off is a settings line by path, not the kind's
([kind](../../tools/repo/docs/contracts/repo/kind.md)): `checkProfiles.poc` in
[settings.yaml](../conventions/settings.yaml), shown by `just flow`, turns off S-4, S-12 and S-17
under `poc/`; S-18 fails a profile that names a hard rule.

## After the verdict

| Verdict | Next |
|---|---|
| `adopted`, `adapted` | `feat` tasks, listed in `promotes`, **rewrite** the code in the product under every check; a choice made is a proposed ADR (`just adr`) |
| `dropped` | Nothing; the card and its rejected ideas stay, so nobody tries it again blind |
| `inconclusive` | A new POC with the question reshaped, or nothing |

When the open question is how it behaves inside the real system, the promotion is tracer mode: a
`feat` task behind a flag, with an expiry and a removal task ([tracks](../design/adaptive/tracks.md#promotion)).

## What the tools do

`just check` runs S-24 on each card (folder, task, sections, entries, `src/` against `code`, `run`)
and warns past `expires`; S-25 on every import into `poc/` from outside ([structure check](../design/structure-check/README.md)).
`just lists` writes `poc/README.md`, a row a card, once a first card exists; a fresh copy has none.
Not built: `inputs/` and the measure fixed after the first attempt, which the judge reads by hand;
the header against its schema is B3's.
