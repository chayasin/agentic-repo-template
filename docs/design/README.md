# Design — what is built and why

*The folder map ([conventions §8](../conventions/docs.md)). One topic per doc; a doc past 150 lines
becomes a folder.*

| Doc | What it is |
|---|---|
| [code-structure.md](code-structure.md) | Where each part's code goes, its job, and who may import whom |
| [structure-check/](structure-check/README.md) | `just check structure`: how the checks run, their settings, one file per check |
| [finding-files/](finding-files/README.md) | How people find a file (the folders and their maps) and how agents do (the index) |
| [requirements.md](requirements.md) | Requests, requirements and the index: how a change of mind (add a button, then delete it) is tracked |
| [tools-in-rust.md](tools-in-rust.md) | The repo's tools as one Rust binary: why it is fast, measured at a year of records, the budgets, the port |
| [folders.md](folders.md) | Records cut by year, month, milestone and area, so a person can browse them at any size |
| [ai-workflow.md](ai-workflow.md) | The workflow under a heavy AI workload: roles, hooks, the queue, review notes, what stays fixed |
| [adaptive/](adaptive/README.md) | Phase 2, proposed: two tracks (the standard build; research with POCs), the template adapting itself with the owner gating, projects that last for years; contracts first, then docs, then build |
| [choosing-the-stack.md](choosing-the-stack.md) | Used once, in D-2: the product's stack, fastest first, a slower choice only for a named reason |
