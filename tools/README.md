# tools — the repo's own tools

*The folder map ([conventions §8](../docs/conventions/docs.md)). Tools for working on this repo, not
part of the product. Each is one folder with its own `README.md`, or one script. Rust, whatever the product's
language ([tadr-8](../docs/adr/template/tadr-8-the-repo-s-tools-are-rust-the-product-s-stack-is-the-project-s.md)).*

| Path | What it is |
|---|---|
| [repo/](repo/README.md) | The Rust tool: the agents' layer over the folders (`just find`, `just related`, `just symbol`, `just sql`), the structure check with the comment and file-length checks, the generated lists, the record and branch commands, `just move` and `just split` |
| [publish.sh](publish.sh) | Makes the public copy of the template, staged in a clone of the public repo ([workflow §10](../docs/workflow/branches.md)) |
