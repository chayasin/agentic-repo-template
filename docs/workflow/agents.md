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
  **The reviewer gives its verdict with `just review <ID> approve|changes "<notes>"` and never lands.**
  It works as the owner and stops only for a critical decision. **The coordinator lands**, in the main
  checkout, once the head is approved; lands go one at a time ([§10](branches.md)). A push or a pull
  request waits for the owner.
- Before a commit: `just check`, or `just commit <message file>`, which runs it.
- `gh auth switch -u {{GITHUB_ACCOUNT}}` before any `gh` command here ([AGENTS.md rule 8](../../AGENTS.md)).
- When a decision is the owner's, stop and ask, with the details; do not guess it. Otherwise go on.
  Work that does not depend on the answer may go on, written on the recommendation and marked as such.
- **Memory.** Agents may run at once; Rust compiles wait their turn at a machine-wide gate that also
  waits for free memory ([.cargo](../../.cargo/README.md)), so a small machine does not run out.
  Waiting there is normal: do not work around it. Lands run one after another.
- **Idle agents stop.** An agent that is idle or waiting keeps spending tokens: end it, and start
  another when there is work.
- **Start when unblocked in fact**, not when the board's `blocked_by` clears: if the blocker's result
  is on `main` or in its branch ([stacked branches](from-message-to-task.md)), the task may start.
- Research may run several agents in parallel. Every finding is saved in `docs/reference/` with its
  source; nothing is published outside the repo.

## Every brief's lines

A brief names the role and the task ([conventions §10](../conventions/context.md)); these hold for
every agent of the role, so a brief does not repeat them. Each was added after something went wrong.

**Builder**

- Work as [§6](#6-agents) says: `just start`, `just commit`, no landing, no push.
- Never read or print a secrets file; a script that needs a secret loads it and prints nothing.
- Stream a large file, never load one whole: the machine is shared with other builders.
- Others work at once: keep to your task's files and one narrow seam; the brief names who owns the rest.
- Do not start a multi-day run: write its script, report the command ([long jobs](#long-jobs)).
- Report: the commit, the numbers measured (not estimated), what failed, what is left.

**Reviewer**

- Check the claims against the data, not only the diff: query the output read-only, hand-count a sample.
- Approve unless there is a real defect; a small issue goes in the notes as a follow-up.
- Build only when needed, in your own build folder ([builds](#builds-and-disk)).
- Report the verdict in a few lines; the findings go in the review notes.

**Coordinator**, the session in the main checkout

- Land, stop idle agents and start unblocked work as [§6](#6-agents) says.
- Hand each finding to the builder whose task fixes it, with the evidence file.

## Long jobs

A run that takes hours or days (a crawl, a load, a build of data):

- **Resumable.** Its state is on disk; show a resume after a kill before handing it over.
- **Errors recorded, not fatal.** One bad item (a 404) is written down and skipped; it never stops the run.
- **Results written as they arrive**, not held for the end: a run that dies late still leaves its work.
- **A shared rate limit has one gate** (a file every process uses), and a 429 stops the run.

## Builds and disk

- **Never build in `/tmp`.** On Linux it is often RAM (tmpfs); on macOS it is on disk, but shared and
  cleared either way. A `Cargo.toml` left there that declares `[workspace]` or does not parse breaks
  every cargo build below it.
- **A product's build folder is per worktree and inside it.** The `justfile` exports `CARGO_TARGET_DIR`
  as the main checkout's `tools/repo/target` for every recipe, a setting for the repo tool only; a
  product's build recipe sets its own, such as `CARGO_TARGET_DIR=target` on that recipe, so the folder
  sits in the worktree and `just land` removes it with it. Shared between tasks it gives false compile
  errors from other branches' builds; outside the worktree it is never removed, and the disk fills.
- **The repo tool's `tools/repo/target` stays shared**, by design: every worktree builds into the main
  checkout's, under a lock ([tools/repo](../../tools/repo/README.md)).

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
