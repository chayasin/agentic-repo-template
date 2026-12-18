# The checks, contracts and done

*Part of [Workflow — how work moves from an idea to `main`](README.md).*

## 3. The checks

One command, `just check`, runs them all; `just check rust` and `just check structure` run one half.
The `commit-msg` hook that `just setup` installs runs it before every commit, and CI
([check.yml](../../.github/workflows/check.yml)) on every push and pull request. The hook skips the
Rust checks unless staged paths include `tools/repo/`, `justfile` or `.github/`; `just check` runs all.

| Check | Tool | When |
|---|---|---|
| Lint, with the function limits of [§9](../conventions/simple-code.md) | `cargo clippy -D warnings` | every check |
| Format | `cargo fmt --check` | every check |
| Unit and end-to-end tests | `cargo test` | every check |
| Structure, no comments ([ADR-0003](../adr/0003-code-carries-no-comments.md)), file length | S-1 to S-14, S-17 and the comment check ([structure check](../design/structure-check.md)) | every check |
| Contracts: every JSON Schema under `contracts/schemas/` (subfolders too) is valid; every fixture in `contracts/fixtures/` passes its schema, or, named `<schema>.invalid[.<case>].json`, fails it; every schema is reached, from a schema with a fixture, by following `$ref`s (file name, `file#fragment` or `$id`) ([§4](#4-changing-a-contract)) | `repo contracts` (`jsonschema` crate, offline) in [tools/repo](../../tools/repo/README.md); `just check contracts` | every check; does nothing while `contracts/schemas/` and `contracts/fixtures/` are both absent (an OpenAPI-only `contracts/` is fine) |
| {{The project's own checks: end-to-end, the hard rules of the principles}} | | |

**The local loop.** `just setup` installs the pinned tools and the git hook. `just test` runs the unit
tests while working, and `just check` runs everything before a commit.

**Fixed and settings.** Fixed: one command checks everything, and a red check blocks the commit and the
merge. Settings: the Rust version, pinned in `tools/repo/rust-toolchain.toml`; which check runs when, in the `justfile`.
A new check is a row here and a recipe there.

## 4. Changing a contract

1. Change the doc in `docs/contracts/`, then the JSON Schema and its fixtures in `contracts/`.
2. Bump its version: a new optional field is a minor change; anything that can break a reader is a
   major change, which needs an ADR and, for stored data, a migration with a test.
3. Regenerate the types; every implementation's tests must pass on the new fixtures.
4. **An HTTP API's contract is its OpenAPI file**, written first by hand; the server is generated from
   it or tested against it, and the Swagger page reads it, so the code needs no doc comments
   (ADR-0003 holds).
5. **Before v1.0**: a contract that no schema or stored data reads yet is a `0.x` draft. A change that
   breaks it bumps the minor and says what broke in its status line; it needs no ADR.

## 5. Definition of done

A task is done when its result is where the task said, its checks pass, the docs it touched are
updated, it is merged, and the task is closed. A design task is done when its document is written,
linked, and accepted by the owner.
