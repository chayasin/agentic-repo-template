# tools/repo/tests/git-rules — the git rules, end to end

Each test makes a temporary git repo, runs `repo check` there and reads the S-9, S-10 and S-14 lines.
They are the TypeScript tests of `git-checks.ts` and `branch-checks.ts`, ported.

| File | What it is |
|---|---|
| [main.rs](main.rs) | The test crate: its modules |
| [support.rs](support.rs) | Makes the committed tree, runs the binary with git's own settings neutral |
| [fixtures.rs](fixtures.rs) | The old-places tree, the move to the new places, and the output filters |
| [kept.rs](kept.rs) | S-9 records kept (words, ADRs, tasks, sessions, rule numbers) and S-10 the owner's folder: what the commit takes, not an untracked file beside it |
| [moves.rs](moves.rs) | S-9 moves: `Tree-Move:`, requests byte for byte, older settings, the fork point |
| [branch.rs](branch.rs) | S-14 the branch name, the task it names, records on a work or hotfix branch |
