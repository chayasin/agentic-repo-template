# tools — the repo's own tools

*The folder map ([conventions §8](../docs/conventions/docs.md)). Tools for working on this repo, not
part of the product. Each is one folder with its own `README.md`. Rust, whatever the product's
language ([ADR-0008](../docs/adr/0008-the-repo-s-tools-are-rust-the-product-s-stack-is-the-project-s.md)).*

| Folder | What it is |
|---|---|
| [repo/](repo/README.md) | The Rust tool: the agents' layer over the folders (`just find`, `just related`, `just symbol`, `just sql`), the structure check with the comment and file-length checks, the generated lists, the record and branch commands, `just move` and `just split` |
