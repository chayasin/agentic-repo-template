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
| [conflicts.rs](conflicts.rs) | `land` when main moved after the check, when the rebase conflicts, when a hotfix's pick conflicts |
| [releases.rs](releases.rs) | `release` in order and a hotfix landed on its release line and picked onto main |
| [races.rs](races.rs) | A folder left at the old lock name; two starts of one task at once |
