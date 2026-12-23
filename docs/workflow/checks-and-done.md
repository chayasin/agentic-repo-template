# The checks, contracts and done

*Part of [Workflow — how work moves from an idea to `main`](README.md).*

## 3. The checks

One command, `just check`, runs them all; `just check rust` and `just check structure` run one half.
The `commit-msg` hook that `just setup` installs runs it before every commit, and CI
([check.yml](../../.github/workflows/check.yml)) on every push and pull request. The hook skips the
Rust checks unless staged paths include `tools/`, `.cargo/`, `justfile`, `.github/` or `docs/conventions/settings.yaml` (the Rust tests read it); `just check` runs
all. `just check changed [<base>]` does the same for a branch's change since `<base>` (default `main`);
`just land` runs it, or the full check, as the profile's `rustAtLand` says ([§11](flow-profiles.md)); a
release always runs the full check.

A green result is kept in `.index/check-cache/` (git-ignored), keyed on the working tree (tracked and
untracked, not ignored), the staged tree, the tool binary, the part and message, `HEAD`, the branch,
`main`, `REPO_BASE`, `GITHUB_HEAD_REF` and today's date (an exception's `until`): the same key again
passes at once, so the reviewer's and the land's repeat runs cost nothing. A failure is never kept;
any change runs every check again; a skip-worktree or assume-unchanged file turns the cache off. Not
in the key: what a symlink points to outside the tree, and ignored files a check reads (an
excluded `docs/roles/` or `contracts/` file): change one, run `just check-run`. CI starts with none
(2026-12-19, feat-111).

| Check | Tool | When |
|---|---|---|
| Lint, with the function limits of [§9](../conventions/simple-code.md) | `cargo clippy -D warnings` | every check |
| Format | `cargo fmt --check` | every check |
| Unit and end-to-end tests | `cargo test` | every check |
| Structure, no comments ([tadr-3](../adr/template/tadr-3-code-carries-no-comments.md)), file length | S-1 to S-14, S-17, S-18 and the comment check ([structure check](../design/structure-check/README.md)) | every check |
| Contracts, in `tools/repo/contracts/` and a project's `contracts/`: every JSON Schema (subfolders too) is valid; each `<schema>.example.json` passes its schema; each case of `<schema>.cases.tsv`, applied to the example, is refused, or accepted when it says so ([format](../../tools/repo/docs/contracts/README.md#the-cases-file)); every schema is reached, from a schema with an example, by following `$ref`s (file name, `file#fragment` or `$id`); the live `docs/conventions/settings.yaml` passes `repo-settings.json` ([§4](#4-changing-a-contract), [settings contract](../../tools/repo/docs/contracts/repo/settings/README.md)) | `repo contracts` (`jsonschema` crate, offline) in [tools/repo](../../tools/repo/README.md); `just check contracts` | every check; a folder with no JSON is skipped (an OpenAPI-only `contracts/` is fine); the old `contracts/fixtures/` fails |
| {{The project's own checks: end-to-end, the hard rules of the principles}} | | |

**The local loop.** `just setup` installs the pinned tools and the git hook. `just test` runs the unit
tests while working, and `just check` runs everything before a commit.

**Fixed and settings.** Fixed: one command checks everything, and a red check blocks the commit and the
merge. Settings: the Rust version, pinned in `tools/repo/rust-toolchain.toml`; which check runs when, in the `justfile`.
A new check is a row here and a recipe there.

## 4. Changing a contract

1. Change the doc in `docs/contracts/`, then the JSON Schema, its example and its cases in `contracts/`
   (the tool's own: `tools/repo/docs/contracts/`, `tools/repo/contracts/`, changed in the template only).
2. Bump its version: a new optional field is a minor change; anything that can break a reader is a
   major change, which needs an ADR and, for stored data, a migration with a test.
3. Regenerate the types; every implementation's tests must pass on the new example and cases.
4. **An HTTP API's contract is its OpenAPI file**, written first by hand; the server is generated from
   it or tested against it, and the Swagger page reads it, so the code needs no doc comments
   (Q-3).
5. **Before v1.0**: a contract that no schema or stored data reads yet is a `0.x` draft. A change that
   breaks it bumps the minor and says what broke in its status line; it needs no ADR.

## 5. Definition of done

A task is done when its result is where the task said, its checks pass, the docs it touched are
updated, it is merged, and the task is closed. A design task is done when its document is written,
linked, and accepted by the owner.
