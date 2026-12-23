# Glossary

One meaning per term, used the same way in the docs, the code and the product. The project's own terms
are added below the workflow's.

| Term | Means |
|---|---|
| **The owner** | The person whose project this is; the only one who accepts an ADR or a rule, and the only one who writes `human_review/` |
| **Request** | One message of the owner, recorded word for word in `records/requests/` |
| **Record** | A request, question, task or session: one file with a YAML header ([headers](../conventions/headers.md)) |
| **Task** | One piece of work with an ID (`<kind>-n`, `feat-102`), a milestone and a state |
| **Session** | One sitting of work; its `## Now` is where things stand, shown by `docs/status.md` |
| **ADR** | One decision and its reasons, numbered, never reused ([tadr-1](../adr/template/tadr-1-record-decisions.md)) |
| **The review agent** | An agent, not the builder, who reviews a pull request as the owner would, and gives the verdict, never landing ([workflow §9](../workflow/code-review.md)) |
| **The layer**, **the index** | The SQLite database in `.index/`, built from the files; the files are the truth (SQLite; [tadr-4](../adr/template/tadr-4-records-are-files-and-turso-indexes-them.md), [tadr-5](../adr/template/tadr-5-the-index-is-sqlite-with-fts5-built-into-bun.md)) |
| **Contract** | What one part promises another, written in `docs/contracts/`, then made machine-readable as a JSON Schema in `contracts/`, with an example and a cases file; the template's own are in `tools/repo/docs/contracts/` and `tools/repo/contracts/` |
| **Fixture** | A contract's example, `<schema>.example.json`, and its cases, `<schema>.cases.tsv`, the changes the schema must refuse or accept; run by every implementation's tests |
| **Part** | One folder of code with one job, imported only through its entry file ([code structure](../design/code-structure.md)) |
| {{The project's own terms}} | |
