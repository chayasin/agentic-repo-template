# Agents

*Part of [Workflow — how work moves from an idea to `main`](README.md).*

## 6. Agents

- Read [status.md](../status.md), then the task, then your role's list in
  [conventions §10](../conventions/context.md), then only what `just find` and `just related` give
  ([tools/repo](../../tools/repo/README.md)).
- A subagent's brief has four parts: its role, the task, the related files, the limits; the role's list
  is named, never copied ([conventions §10](../conventions/context.md)).
- One task per branch, one branch and one worktree per agent ([§10](branches.md)). On `main` only
  the record commands commit; code and docs reach it by `just land`, after the review agent's word.
  The review agent works as the owner and lands without asking, stopping only for a critical
  decision. A push or a pull request waits for the owner.
- Before a commit: `just check`, or `just commit <message file>`, which runs it.
- `gh auth switch -u {{GITHUB_ACCOUNT}}` before any `gh` command here ([AGENTS.md rule 8](../../AGENTS.md)).
- When a decision is the owner's, stop and ask, with the details; do not guess it. Otherwise go on.
  Work that does not depend on the answer may go on, written on the recommendation and marked as such.
- Research may run several agents in parallel. Every finding is saved in `docs/reference/` with its
  source; nothing is published outside the repo.

## Scripts over steps

Any step of the workflow that can be a script is a script, run by `just`. A script costs no tokens,
gives the same result every time, and is tested. An agent writes what needs judgement (the words of a
doc, a decision, a review) and runs a script for the rest. **A step done by hand twice is a script to
write**, test first, in `tools/`.

| Step | Script |
|---|---|
| Checking links, lengths, maps, status lines, names and records | `just check structure` |
| Moving a file or splitting a doc, then fixing every link | `just move`, `just split` |
| Recording the owner's message | the `UserPromptSubmit` hook (`repo request --hook`); by hand `just request`, the quote on its input |
| A new ADR with the next free number | `just adr "<title>"` |
| A new question; closing it with its answer | `just ask "<title>" < body` (body on stdin: Now, Choices, Recommendation), `just answer Q-n …` |
| A new task; closing it | `just task M1 "<title>"`, `just done D-n "<result>"` (paths after the last ";" that exist go into `result:`; others are reported) |
| A new session, the last one's Now carried forward | `just session <slug> "<title>"` |
| Every list, the board and `status.md` | `just lists` |
| The commit: the checks, then the message | `just commit <message file>` |
| A task's branch, landing it, a release, a hotfix, the branches' health | `just start`, `just land`, `just release`, `just hotfix`, `just branches` |
