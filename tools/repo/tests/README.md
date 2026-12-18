# tools/repo/tests — the binary run end to end

| File | What it is |
|---|---|
| [flows.rs](flows.rs) | `find` in English and Thai, `check` on a broken link and an unmapped file, a refresh that reads nothing |
| [queries.rs](queries.rs) | `related` for an ID (grouped, tests hidden until `--all`), `symbol` on Rust code, `sql` read-only |
| [context.rs](context.rs) | `context <ID> [role]`: task, its messages, related files, role list, limits |
| [common/](common/README.md) | The small tree and the helpers both test files share |
| [lists.rs](lists.rs) | `lists` writes each list and then nothing; `check` finds a stale list, and a work branch leaves the record lists to main |
| [views.rs](views.rs) | The generated month, log, done, board and status pages on a small tree |
| [structure.rs](structure.rs) | `check` on a tree that fails each of S-1 to S-5, S-7, S-11, S-12, the Rust comment check, the file-length check S-17 and an exception, and on one that passes |
| [crates.rs](crates.rs) | S-12 on Rust crates, read from each crate's `Cargo.toml`, with and without a name prefix: an allowed arrow and an outside dependency pass; a forbidden, dotted, quoted, renamed, target-specific, build or workspace dependency, a crate dir with no row and a manifest that is not TOML fail |
| [record/](record/README.md) | `request`, `ask`, `answer`, `task`, `done`, `session` and `adr` in a temporary git repo: the files, their commits, the refusals |
| [regroup.rs](regroup.rs) | `regroup` is refused and changes nothing (the move ran once, on main) |
| [record/](record/README.md) | `request`, `ask`, `answer`, `task`, `done`, `session` and `adr` in a temporary git repo: the files, their commits, the refusals; tasks and questions filed by ID, S-16, paging, `file-by-id` |
| [records.rs](records.rs) | `check` on an ADR, a question, a task and a session whose headers are wrong |
| [tree.rs](tree.rs) | `move` and `split` in a temporary git repo: links, settings, a request's header, the owner's folder |
| [guard.rs](guard.rs) | `guard` on the owner's folder, records in a linked worktree, in the main checkout and off `main` |
| [contracts.rs](contracts.rs) | `repo contracts` on a small `contracts/` tree: none, or only an OpenAPI file, is nothing to check; a good tree passes (a `$ref` between schemas, schemas in subfolders, a schema reached by `$id` and fragment, one reached through a property named `default`); an `.invalid` fixture must fail its schema and fails the check when it passes; an extra field, a failure through a referenced schema, a fixture with no schema, an invalid schema, a duplicate schema name, a schema no fixture reaches (alone, in a ref cycle, named in a description or in an example), broken JSON and a missing folder each fail; the longest schema name wins |
| [fastpath.rs](fastpath.rs) | `just tools` skips cargo when the worktree's copy is newer than every source, and builds when it is missing or a source is newer |
| [worktrees.rs](worktrees.rs) | A test binary built in one worktree of a throwaway repo, run from another, reads the settings of the one running it |
| [git-rules/](git-rules/README.md) | `check --message` on temporary git repos: S-9 records kept and moved, S-10 the owner's folder, S-14 the branch |
| [branches/](branches/README.md) | `start`, `land`, `release`, `hotfix` and `branches` on temporary git repos, with a stand-in for `just` on the path |
| [seen.rs](seen.rs) | The stale-list check remembers each group of lists by a hash of its inputs and its files, and rebuilds only a group whose inputs or files changed |
| [cargofolder.rs](cargofolder.rs) | `cargo.sh` rebuilds when it runs from a new folder with the same sources, and not when it runs again from the same one |
