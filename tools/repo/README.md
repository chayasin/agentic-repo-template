# tools/repo — the repo's own tool, in Rust

*From [the tools in Rust](../../docs/design/tools-in-rust.md), [ADR-0008](../../docs/adr/0008-the-repo-s-tools-are-rust-the-product-s-stack-is-the-project-s.md).
One binary, copied to `target/own/repo` from `release/repo`, built by `just setup`, and again by `just tools`, which every recipe that
calls it runs first. Every worktree builds into the main checkout's `tools/repo/target`
(`CARGO_TARGET_DIR`, set in the `justfile`), through [cargo.sh](cargo.sh): it takes a lock, and when
this worktree's sources or folder path differ from those last built it touches them so cargo rebuilds, which is
correct, and costs a full rebuild at each switch. Each worktree runs its own copy, `target/own/repo`, so a rebuild elsewhere never changes it; `just tools` skips cargo when that copy is newer than every source, and `cargo.sh` touches it after each build. **No source may fix a path at build time** (`env!("CARGO_MANIFEST_DIR")`, `include_str!` of a repo file): the shared folder hands one worktree's build to another, so tests read `std::env::var("CARGO_MANIFEST_DIR")` at run time.*

Reads the repo into `.index/index-10.sqlite` (SQLite with FTS5, bundled), reading again only the files
whose time or size changed, and answers from it. Rust only.

| Command | Gives |
|---|---|
| `just index` | Refreshes the index; the counts and the time |
| `just find "<words>" [--kind k] [--status s] [--under path]` | Sections and code, best first, with a snippet; Thai by trigrams |
| `just related <path or ID> [--all]` | Where an ID is defined and named (one line per file with a count; test files only with `--all`), or a file's links, names, imports, tests and map |
| `just symbol <name>` | Where a `pub` (Rust) symbol is defined, and who imports it |
| `just sql "<select>"` | A read-only `select` or `with` on the index, one JSON object a row |
| `repo lists` | Writes the generated lists (requests, ADRs, questions, task board, sessions, `docs/status.md`) from the index, only where they differ |
| `repo check [--message <file>]` | The structure check: S-1 to S-17, the stale lists included, and no comment in a `.rs` file. A task's, session's and question's header, title, line count and sections come from the index's `fields` table; a record's file is read only when it mentions a `§` or `rule N`, links a superseded doc, or a setting makes a text check apply to it, and the ADRs and other docs are read each run (their status line and first lines are in the text); joins `just check` when the port is done |
| `just start <ID> [type]`, `just hotfix <ID> <X.Y>`, `just land <ID> "<result>"`, `just reapprove <ID> "<why>"`, `just release <version>`, `just branches` | The branch commands of [workflow §10](../../docs/workflow/branches.md): a task's branch in its own worktree, landing it squashed with the record lists, tags, hotfixes, the branches' health. The claim and the records commit run under a lock (an exclusive file lock on `repo-records.flock` in the git common dir, which the system frees when its holder dies); `land` holds it only for the squash and the done commit, and takes its turn first on `repo-land.flock` (one land at a time, `landWaitMinutes`) |
| `just request` (the words on stdin: `repo capture` then `repo request --flush`; the hooks are in [hooks/](hooks/README.md)), `just ask "<title>" < body` (the body, with `## Now`, `## Choices` and `## Recommendation`, is read from stdin; an empty one or one without Now and Recommendation is refused), `just answer Q-n R-YYYYMMDD-k "<answer>" "<where it went>"`, `just task <milestone> "<title>"`, `just done <ID> "<result>"`, `just session <slug> "<title>"` | Write one record byte for byte (`request` refuses words identical to one of the last `requests.repeatWindow` messages, filed or waiting, unless given `--again`; the hook records every prompt), rewrite every list, and commit it on `main` as `records: <what>` (for example `records: D-33 opened`), under the same lock as `start` and `land`; refused outside a clean main checkout on `main`. `start` and `land` write their records in-process too |
| `just want "<what>" R-… [--area a]`, `just change RQ-n R-… "<what>"`, `just drop RQ-n R-… "<why>"`, `just task <milestone> "<title>" --for RQ-n` | The requirements ledger ([requirements](../../docs/design/requirements.md)): one record `records/requirements/<area>/rq-<n>-<slug>.md`, an event line in its history, committed as `records: RQ-n wanted`, under the same lock. `drop` drops the open tasks `for` it and opens "Undo B-n" (`undoes`) for each done one, naming its commit (`Task: B-n` in the message); the last task done makes it `met`. The area defaults to `general`. S-15 holds it |
| `just req RQ-n`, `just reqs [--state s] [--area a]` | From the index tables `requirements` and `requirement_events`: the story (events with the owner's words, tasks with state and commit), or the list |
| `just adr "<title>"` | The next ADR, `proposed`, and the ADR list; on a branch, commits nothing |
| `repo file-by-id [--dry-run]` | The one-time move of flat tasks and questions to their ID's range folders (`records/tasks/done.md` to `done/README.md`), links rewritten, the `flat` setting removed, the lists written, all staged; commit it with a `Tree-Move:` line ([folders](../../docs/design/folders.md)) |
| `repo move <from> <to>`, `repo split <doc>` | `git mv` and every link to the path rewritten, the settings' `places` followed, a request's header links only, the owner's folder untouched; `split` cuts a doc at its `##` headings into a folder with a `README.md` map ([workflow §8](../../docs/workflow/changing-docs-and-tree.md)) |
| `repo regroup` | Refused: requests and sessions are already in their layout; nothing is changed |
| `repo capture`, `repo request --flush`, `repo tool-untouched` | The inbox: capture stores one JSON file from the hook's stdin, exits 0 always; flush files it (see [workflow §1](../../docs/workflow/from-message-to-task.md)); `tool-untouched` exits 0 when staged paths exist and none is under `tools/repo/`, `justfile` or `.github/` (`check` then skips the tool's Rust checks) |
| `repo contracts` | Does nothing while `contracts/schemas/` and `contracts/fixtures/` are both absent (an OpenAPI-only `contracts/` passes); once either exists, both must. Builds every JSON Schema under `contracts/schemas/`, subfolders too (any draft up to 2020-12 by its `$schema`; relative `$ref`s resolve between the files, no network); a file name used twice fails. Validates every `contracts/fixtures/` file against the schema its name starts with (`<schema>[.<case>].json` picks `<schema>.json`, the longest match, and must pass); `<schema>.invalid[.<case>].json` must fail it, and passing is the error. Then follows the real `$ref` values (file name, `file#fragment`, `$id`; not inside `enum`, `const`, `examples`, `default` as keywords; a property of that name still counts) from every schema that has a fixture, and fails a schema it does not reach. Known limit: only a schema's top-level `$id` is known, so a `$ref` to an `$id` declared inside `$defs` does not count as reaching the schema that holds it. No index; `just check contracts` |
| `repo guard <path>` | Exit 2 with one line when the path is the owner's, or a record outside the main checkout on `main`; exit 0 otherwise; no index, under 10 ms |

Lists sort names by bytes; the settings' lower-case kebab names make that equal to a locale sort.

`just check slow` runs the `#[ignore]`d tests (the cross-worktree build, about 90 s); `just check all` does not, CI does.

Set `REPO_TRACE=1` to print the time of each phase.

| File | What it is |
|---|---|
| [Cargo.toml](Cargo.toml), [Cargo.lock](Cargo.lock) | The crate and its pinned dependencies |
| [rust-toolchain.toml](rust-toolchain.toml) | The pinned Rust version, with clippy and rustfmt |
| [clippy.toml](clippy.toml) | The limits of [simple code](../../docs/conventions/simple-code.md): 40 lines a function, 4 parameters, complexity 10 |
| [cargo.sh](cargo.sh) | Runs cargo under a lock on the shared target folder, rebuilding when the hash of the sources and the folder it runs from differs from the last build's, and copies the binary to `target/own/repo` |
| [src/](src/) | One file per module: `walk`, `filing` (a record's folder from its ID), `read`, `markdown`, `kinds`, `store`, `build`, `search`, `queries/`, `code/`, `check/`, `contracts/`, `branch/`, `guard`, `tree/`, `settings`, `fields`, `ledger/` (a requirement's events, its index tables, `req`), `lists/`, `record/`, `main` |
| [hooks/](hooks/README.md) | The script Claude Code's `PreToolUse` hook runs, which calls `repo guard` |
| [tests/](tests/README.md) | End-to-end tests: the binary run on a small tree |
