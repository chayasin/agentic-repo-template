# Code review

*Part of [Workflow — how work moves from an idea to `main`](README.md), §9. Who reads what for it:
[conventions §10](../conventions/context.md).*

## 9. Code review

Every pull request is reviewed by a review agent, who works as the owner and gives the verdict; it never
lands. The coordinator lands an approved head ([§10](branches.md), [ADR-0010](../adr/0010-the-reviewer-gives-the-verdict-and-never-lands-the.md)); the owner reads pull requests on
GitHub when they like.

| Step | Who | What |
|---|---|---|
| 1. Checks | the agent who built it | `just check` green before the pull request ([§3](checks-and-done.md)) |
| 2. Review | a review agent, opus, not the one who built it | Reads the task, the diff and its role's list; writes its findings in the pull request |
| 2b. Verdict | the review agent | `just review <ID> approve\|changes "<notes>"`: git note `refs/notes/review` on the branch's head (line 1 the verdict, then the notes); a new commit needs a new review |
| 3. Fixes | the agent who built it | Fixes each finding on the same branch, or answers why not |
| 4. Merge | the coordinator | `just land <ID> "<result>"` once the head is approved: green `just check`, squash-merged ([ADR-0002](../adr/0002-a-branch-and-a-pull-request-per-task.md)) |

## What the review agent checks

In this order, and it stops at the first that fails badly:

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
catch, and no taste without a rule behind it.
