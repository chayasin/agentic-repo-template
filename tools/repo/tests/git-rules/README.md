# tools/repo/tests/git-rules — the git rules, end to end

Each test makes a temporary git repo, runs `repo check` there and reads the S-9, S-10, S-14, S-17 and S-26 lines.
They are the TypeScript tests of `git-checks.ts` and `branch-checks.ts`, ported.

| File | What it is |
|---|---|
| [main.rs](main.rs) | The test crate: its modules |
| [support.rs](support.rs) | Makes the committed tree, runs the binary with git's own settings neutral |
| [fixtures.rs](fixtures.rs) | The old-places tree, the move to the new places, and the output filters |
| [kept.rs](kept.rs) | S-9 records kept (words, ADRs, tasks, sessions, rule numbers, unless a `Renumber: AGENTS.md` line) and S-10 the owner's folder: what the commit takes, not an untracked file beside it |
| [moves.rs](moves.rs) | S-9 moves: `Tree-Move:`, requests byte for byte, older settings, the fork point |
| [branch.rs](branch.rs) | S-14 records on a work, hotfix or unnamed branch fail; the branch name and the task it names warn |
| [decisions.rs](decisions.rs) | The template's ADRs: the S-9 move to `template/tadr-n` and what it refuses, and S-26 on a `tadr` set to accepted |
| [gate.rs](gate.rs) | S-26: a gated path or an ADR set to accepted needs `Owner-Approved:` naming a hook-recorded message on `main` dated before the commit; `main`'s rule judges a branch, so adding or relaxing it there changes nothing; a role file's Tier 0 cap and a reviewing role's own file |
| [words.rs](words.rs) | S-26: a `hook` message whose words are an agent's or system text or an editor block with no words after it cannot approve, the five filed on 2026-12-22 among them; a plain one can |
| [length.rs](length.rs) | S-17: a touched file the change makes longer fails, measured against the fork point or, on `main`, `HEAD`, and on a push to `main` with `REPO_BASE` set, that commit (on a branch `REPO_BASE` loosens nothing); an untouched, shortened or still-under-the-limit file only warns; a new or moved file fails |
