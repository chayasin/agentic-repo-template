# The structure check

*Status: accepted, 2026-11-30, carried from the template. What catches a miss when a doc or the tree
changes ([workflow §7](../workflow/changing-docs-and-tree.md)). Built in `tools/repo/src/check/` (Rust), run
by `just check structure`, `just commit` and the `commit-msg` hook; its values in
[settings.yaml](../conventions/settings.yaml). Built to last ([AGENTS.md rule 11](../../AGENTS.md)): the
last section says what is fixed and what is a setting.*

## The short answer

One command, `just check structure`, part of `just check`, reads every file in the repo. It prints one
line per problem: the file and line, the check's ID, what is wrong. A failure stops the commit; a
warning is only printed. It reads its numbers and lists from one data file, so changing a convention
never means changing the check's code.

## The checks

Each check has an ID, `S-n`, which is never reused.

| ID | Checks | Level |
|---|---|---|
| S-1 | Every folder is under a path in the AGENTS.md map. Every file at the root is on the settings' list | fail |
| S-2 | No folder is empty or holds only a README. A planned folder is a row in the map, not a folder. A record's place (`places` in the settings) may start with only its generated list | fail |
| S-3 | Each file's name fits its kind: a request is `YYYY-MM-DD-<slug>.md`, an ADR is `NNNN-<slug>.md`, a question `q-<n>-<slug>.md`, a task `<letter>-<n>-<slug>.md`. A task and a question also sit in the folder their ID names, `d/0-999/0-99/` ([folders](folders.md), ADR-0009; the `filing` settings; `flat: true` still lets one sit directly in its place until `repo file-by-id` has moved them). Every other name is lowercase kebab-case | fail |
| S-4 | A doc over the limit fails, and a doc over the aim warns. The generator keeps the generated lists under the limit by splitting them, for example done tasks by month. Request files and the owner's own files are exempt. The latest session's `## Now`, which `status.md` shows, warns past its own aim, a setting (40 lines) | fail, warn |
| S-5 | A doc opens with its title, then its status line. The status line carries a status its kind allows and an ISO date; a part opens with "Part of" its README. Records and ADRs: the header's fields, its states, and IDs that exist. A task: its ID matches its file name, and, on a task file new since the branch left `main`, its milestone's letter (ADR-0009), its heading, its state, a done date only when done or dropped, `blocked_by` when blocked, no two open tasks with one `next`. A session: its date matches its file name, its heading, an `order` unique in its day, and `## Now` in the latest | fail |
| S-6 | Every relative link resolves to a file, and a link to a heading finds that heading. Links inside code are skipped; on a work, hotfix or release branch, links in the records are left to `main` | fail |
| S-7 | A link whose text names "rule N" or "§N" leads to a rule or numbered heading N that exists and is not retired. When the link leads to a split doc's README, N may be in one of its parts | fail |
| S-8 | Every file is in its folder's map, the `README.md`, or, in a folder the settings name (`records/tasks/`), in a page of that folder the `README.md` links (one step, as the task board links each milestone's list), and every folder's map is in its parent's; a folder the settings exempt by name or by a path it is under needs none. Each generated list equals what `just lists` writes; on a work, hotfix or release branch, and on a pull request in CI (named by `GITHUB_HEAD_REF`), the lists made from records (the records' places, `status.md`) are left to `main`, where `just land` writes them | fail |
| S-9 | Compared with the commit where the branch left `main` (on `main`, its tip) and with the last commit, so a record made on the branch counts too: no request's words have changed, no request, ADR, task or session file is gone, and every rule or numbered heading keeps its number. A record moves only to a path with the same file name, in its kind's place in the settings; a request's body, the owner's words, byte for byte, and its header changed only in its links; a move new since the last commit needs a `Tree-Move: <task>` line in the commit message, as `Owner-Approved:` does for S-10 | fail |
| S-10 | Nothing under `human_review/` is in the commit: the paths it takes (the staged index; for a records command, the paths it commits), not every file in `git status`, so an untracked file the owner drops there blocks nothing until a commit takes it. The one way through: the commit carries an `Owner-Approved:` line naming the request file where the owner gave permission | fail |
| S-11 | A live doc links a superseded one | warn |
| S-12 | Every import between parts follows the table in [code structure](code-structure.md), kept as `imports` in the settings: through the entry file, no cycles, no arrow the table lacks | fail |
| S-13 | No live doc uses a word a decision retired: a list in the settings, each word with its replacement and the ADR that retired it. Request files, the log, research and superseded docs are exempt | warn |
| S-14 | The checked-out branch follows [workflow §10](../workflow/branches.md): `main`, `release/X.Y`, `<type>/<id>-<slug>` or `hotfix/X.Y/<id>-<slug>`, and its task exists. A work or hotfix branch changes nothing under the records' places or `status.md`, committed or not. A detached checkout takes its name from `GITHUB_HEAD_REF`, as on a pull request in CI, so a pull request from a branch outside the convention fails; with none, it is skipped | fail |
| S-15 | The requirements ledger ([requirements](requirements.md)): every history event cites a message that exists and is dated that message's day or later; a history only grows, byte for byte, and a requirement's file is never deleted; the header's state is the last event's; no open task serves a dropped requirement (an undo task, `undoes:`, is exempt) and each of its done tasks has an undo task that is not dropped; no open undo task on a wanted requirement; with `REPO_BASE` set (CI sets it to a push's before-SHA) the growth rule here and S-9's request rule compare with it, not the fork point; every `for:` names a requirement and every `undoes:` a task | fail |
| S-16 | No folder holds more than `maxEntries` entries (200, the `filing` settings), files and folders together; the message names the cut to make: by ID range for tasks and questions, by year and month for requests and sessions, subfolders otherwise ([folders](folders.md)). The owner's folder is exempt | fail |
| S-17 | No source file is over 200 lines, and no test file (under a `tests/` folder, or a `tests.rs` module) over 400; the numbers are `fileLines` in the settings, from [simple code](../conventions/simple-code.md) §9 | fail |

S-7 and S-9 together stop numbering drift: S-9 catches a renumbering when it happens, and S-7 catches
a reference to a number that does not exist.

## How it runs

- **What it reads.** The files and git, never the index's database, so a stale index cannot fool it.
- **Speed.** Under a second; a slower check is a bug.
- **The output.** One line per problem, for example
  `docs/workflow/agents.md:12  S-7  "rule 8" leads to no rule 8`, then the totals. Exit code 1 on any failure.
- **Its tests.** For each check, one small tree that fails it and one that passes, written first.
- **An exception** in the settings names the check, the path, the reason and a date to look again;
  past that date the check fails.

## What is fixed, and what is a setting

| | What | How it changes |
|---|---|---|
| Fixed | Each check's ID and meaning. Fail stops a commit, warn does not. The check reads files, not the database. One line per problem | An ADR the owner accepts |
| Settings | Everything in `settings.yaml`: lengths, root files, skipped folders, the owner's paths, places, names, milestones, statuses, exempt paths, warn-only checks, retired words, imports, exceptions | One edit, plus a dated clause in [conventions §8](../conventions/docs.md) |
| Growth | A new check: the next ID (S-18), a failing tree first, then a row here. A new kind of file: a row in the settings, no code. A new top folder: a row in the AGENTS.md map | The change itself, checked like any other |
