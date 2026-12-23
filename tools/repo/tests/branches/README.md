# tools/repo/tests/branches — the branch commands, end to end

Each test makes a temporary git repo with the real settings, a bin folder holding a stand-in for `just`
(its exit code is `STUB_CHECK`; `just lists` runs the tree's `own-lists.sh` if any), and runs the binary; the records are written by the binary itself.
They are the TypeScript tests of `flow.test.ts`, ported; the name tests are unit tests in
`src/branch/names.rs` and `src/branch/version.rs`.

| File | What it is |
|---|---|
| [main.rs](main.rs) | The test crate: its modules |
| [support.rs](support.rs) | Makes the repo and the stand-ins, runs the binary with git's own settings neutral |
| [abandon.rs](abandon.rs) | `abandon` frees a claimed task and keeps its branch; `branches` flags a claim idle for `staleHours` |
| [flows.rs](flows.rs) | `start`, `land` (squash, red check, record lists), `branches` and its flags |
| [generator.rs](generator.rs) | `land` with the landed tree's own list generator, and a failing one in the squash or the close-out leaves main as it was |
| [conflicts.rs](conflicts.rs) | `land` when main moved after the check (by records alone it lands, by code it refuses), when the rebase conflicts, when a hotfix's pick conflicts |
| [releases.rs](releases.rs) | `release` in order and a hotfix landed on its release line and picked onto main |
| [landing.rs](landing.rs) | Records commands during a land's check, lands queued one at a time, a land that waits too long, a review that lands nothing, status and `branches` |
| [races.rs](races.rs) | A folder left at the old lock name; two starts of one task at once |
| [reapprove.rs](reapprove.rs) | `reapprove` carries an approval over a rebase whose conflict was resolved without changing the branch's own changes, and refuses when they changed (a line, its indentation, its function), when the approval is another task's, when the head is approved already, or when no reason is given; accepts main's dated line kept beside its own, either order, and refuses it with a hand edit |
| [scoped.rs](scoped.rs) | `land` asks for the check scoped to the change; `tool-untouched --since` by path; a release runs the whole check |
| [verdicts.rs](verdicts.rs) | `review` writes the verdict line from the findings, refuses an approval with a must-fix, a `changes` with none, a round past `reviewRounds`; `land` writes `Check-Warnings:` and carries the builder's lines |
| [profile.rs](profile.rs) | `flow` prints the profile and a knob; the profile decides the Rust checks at land and the check before an approval; an unnamed profile stops a land |
