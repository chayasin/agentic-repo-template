# The workflow under a heavy AI workload: what holds, what changes

*Status: proposed, 2026-11-30, asked by the owner in
R-20261130-5 and
R-20261130-7.
Task D-9. The branch half is [workflow §10](../workflow/branches.md).*

## The short answer

What holds: every fact in a file, every list generated, a task before work, a branch and a worktree
per task, a review agent who is not the builder, the owner's words kept word for word. What breaks
under load: **three things depend on an agent remembering**, the owner is asked to review every step,
and nothing says how many agents run at once or what happens when one dies. The fix is the repo's own
rule, applied harder: **a step done by hand is a script, and a rule an agent must remember is a hook.**

## The roles, and how many of each

| Role | Model | How many | Writes |
|---|---|---|---|
| Owner | — | 1 | ADR acceptance, answers, the prod approval; nothing else waits on them |
| Coordinator | opus | 1 per repo, in the main checkout | records only: requests, tasks, questions, sessions; dispatches builders |
| Builder | sonnet | up to `maxBuilders` (a setting, 3 to start), each in its own worktree | code and docs of one task |
| Reviewer | opus | 1 per task, never its builder | a verdict on one commit; never lands |
| Extractor | haiku | as needed | nothing in the repo |

## What changes

| # | Now | Under load it fails because | Change | Kind |
|---|---|---|---|---|
| 1 | The agent records each message by `just request` | it forgets, or rewords | Claude Code's `UserPromptSubmit` hook appends the message to the session's request file | hook |
| 2 | The agent reads `status.md` first | wasted turns, missed claims | `SessionStart` hook prints the status, the agent's claimed task and its `just context` | hook |
| 3 | `human_review/` and `records/` are protected by S-10 and S-14 at commit | the agent has already done the work | `PreToolUse` hook on Edit and Write runs `repo guard <path>` (under 5 ms) and refuses it from a builder's worktree | hook |
| 4 | A brief is assembled by hand from §10 | each brief differs; context wasted | `just context <ID> [role]`: the task, its requests and requirements, `related` files, the role's list, the limits, in one call | script |
| 5 | The coordinator picks the next task | two builders take one task; blocked ones are picked | `just next [n]`: the ready tasks (open, nothing blocking, by `next`), up to the free builders; `just start` claims under a lock | script |
| 6 | The review is a comment | an approval outlives the commit it read | `just review <ID> approve\|changes "<notes>"` stores the verdict as a git note on the branch's head; `just land` refuses a head without an approval, so a new push needs a new review | script |
| 7 | One `just land` at a time, by hand | landings race on `main`, a half-made squash | `just land` takes its turn on a lock (`landWaitMinutes`), so lands never run beside each other; each rebases onto what the last landed, and a `main` moved by records commits alone does not refuse it | script |
| 8 | A task can grow without limit | big AI diffs review badly | the reviewer cuts the task; 2026-12-19, feat-104: `just land`'s warning over `maxDiffLines` is gone (it fired on most lands, no review named size) | rule |
| 9 | A dead agent's task stays claimed | the work stalls silently | `just branches` flags a claim with no commit in `staleHours`; `just abandon <ID>` frees the task and keeps its branch | script |
| 10 | The owner reviews each step before the next | the owner is the queue | the reviewer reviews each step; the owner reviews milestones, ADRs and prod, and answers questions | rule |
| 11 | The commit hook runs everything | slow commits under load | the commit hook runs the full check (fmt, clippy, tests, structure) only if staged paths include `tools/`, `.cargo/`, `justfile`, `.github/` or `docs/conventions/settings.yaml`, else structure only (under 150 ms); `just check` and CI run the full check | script |
| 12 | Facts repeat across docs | agents read the same rule five times | one home per rule (the earlier review): commands from `just --list`, a task's life in workflow §2 only | docs |

## From the conventions research

[ai-code-conventions](../reference/ai-code-conventions.md), trusted sources since 2026-03, adds five
rows to the twelve above: a lint message names its fix; the reviewer is another model family than the
builder, and never the coordinator that ran the work; test diffs get the closest read, and mutation
testing judges the tests; a pull request carries its purpose and its test output, and review depth
follows risk (auth, payment, data get two reviewers and the owner); a weekly cleanup task fights the
measured decay of agent code. The owner kept the ban on every comment
(Q-2): an agent reads the code, or
the related docs, which costs fewer tokens; code and docs stay apart so the docs can be organised.

## What stays fixed, and what the project chooses

**Fixed by the template** ([tadr-8](../adr/template/tadr-8-the-repo-s-tools-are-rust-the-product-s-stack-is-the-project-s.md)):
the records, the checks, the tools in Rust, the branch convention, the roles and their hooks. A
project changes them only by an ADR.
**Chosen by the project:** its product's stack ([choosing the stack](choosing-the-stack.md)), its
environments, its milestones, its extra checks: all settings or rows, no tool code.

## The order

Rows 1 to 3 (hooks) and 4 (`context`) first: they cut the most turns. Then 5 to 9 with the branch
commands' port to Rust (D-8, step 5). Then 10 to 12, which are words.
