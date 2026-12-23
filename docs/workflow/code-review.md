# Code review

*Part of [Workflow — how work moves from an idea to `main`](README.md), §9. Who reads what for it:
[the reviewer's role file](../roles/reviewer.md).*

## 9. Code review

Every pull request is reviewed by a review agent, who works as the owner and gives the verdict; it never
lands. The coordinator lands an approved head ([§10](branches.md), [tadr-10](../adr/template/tadr-10-the-reviewer-gives-the-verdict-and-never-lands-the.md)); the owner reads pull requests on
GitHub when they like.

| Step | Who | What |
|---|---|---|
| 1. Checks | the agent who built it | `just check` green before the pull request ([§3](checks-and-done.md)) |
| 2. Review | a review agent, not the one who built it; its model by risk (below) | Reads the diff, the task's acceptance lines and the checklist of the change's kind; writes its findings in the pull request |
| 2b. Verdict | the review agent | `just review <ID> approve\|changes "<notes>"`: git note `refs/notes/review` on the branch's head, line 1 the verdict line `<verdict> task=… round=… must=… should=…` the tool writes ([verdict](../../tools/repo/docs/contracts/repo/verdict.md)), then the notes; a new commit needs a new review |
| 3. Fixes | the agent who built it | Fixes each finding on the same branch, or answers why not |
| 4. Merge | the coordinator | `just land <ID> "<result>"` once the head is approved: green `just check`, squash-merged ([tadr-2](../adr/template/tadr-2-a-branch-and-a-pull-request-per-task.md)) |

## By risk, once

The coordinator starts the review with the model the profile names ([§11](flow-profiles.md); `just flow
reviewHigh`, `just flow reviewLow`), by the change's risk:

| Risk | Change | Model knob |
|---|---|---|
| High | code, contracts, principles, gates (checks, hooks, CI), owner-gated paths, anything in `tools/`, `justfile`, `.claude/` | `reviewHigh` |
| Low | research, design and plan docs, other docs | `reviewLow` |

One review a task. A round two happens only when round one asked for changes, and then reads only what
was asked: the findings and the commits that answer them (`reviewRounds` is the most). With
`secondReviewer` a high-risk change is read by a second agent, with no sight of the first one's notes.
The reviewer's role file stays thin; this section is the rule, and `just review` does not pick a model.

## What the reviewer gets, and does not

It gets the task, its **acceptance lines**, the diff (`git diff main...<branch>`) and the checklist
below for the kind; it opens another file only to check a claim the diff makes. It does not re-read for
what a machine checks ([§3](checks-and-done.md)): format, lint, tests, structure, contracts, comments,
lengths. It confirms each acceptance line holds, then reads for what no check can.

## What the review agent checks

For code, in this order, stopping at the first that fails badly:

1. **The task.** It does what the task says, and nothing else.
2. **The rules that cannot bend**: [principles](../principles.md).
3. **The contract.** A boundary crossed matches its contract doc, changed first ([§4](checks-and-done.md)).
4. **Correct.** Each path does the right thing, errors included; the tests prove it, and a fixed bug has
   its failing test.
5. **Simple** ([§9](../conventions/simple-code.md)). Nothing too smart; no code for later; nothing that
   already exists written again (it searches with `just find` and `just symbol`).
6. **In its place** ([code structure](../design/code-structure.md)). The right part, the right module,
   imports in the allowed direction.
7. **The conventions** ([§2 to §7](../conventions/code.md)) that the tools do not already check.

## A finding

One per problem: the file and line, what is wrong, what goes wrong because of it, the fix, and its
weight: **must fix** (steps 1 to 4), **should fix** (5 and 6), or **note**. Nothing the checks already
catch, and no taste without a rule behind it. In the notes, the findings sit under a line `MUST FIX`
or `SHOULD FIX`, one list item each at the line's start (`1.`, `-`): `just review` counts them for the
verdict line, refuses `approve` with a must-fix, `changes` with none, and `changes` past `reviewRounds`
(an approval is always written, so a last fix can land) (2026-12-19, design-88).

**A doc** (research, design, plan): the task's acceptance lines hold; each claim has its source or says
it is a guess; nothing contradicts an accepted ADR or the [principles](../principles.md); it is short,
linked from its map, and says what the owner must decide.
