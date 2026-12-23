# tools/repo/contracts — the template's own formats, machine-checked

*The folder map ([conventions §8](../../../docs/conventions/docs.md)). Each schema's meaning is in its
doc in [docs/contracts/repo/](../docs/contracts/repo/README.md). Beside each schema `<name>.json`: one
`<name>.example.json` it accepts, and `<name>.cases.tsv`, the changes to that example it must refuse or
accept ([the format](../docs/contracts/README.md#the-cases-file)). A published copy has the schemas
only; `repo contracts` checks this folder and a project's `contracts/`.*

| Schema | Example, cases | What |
|---|---|---|
| [repo-common.json](repo-common.json) | — | Shared `$defs`: `name`, `names`, `description`, `path`, `paths`, `lessonId`, `taskId`, `kindName`, `taskWordId`, `questionId`, `reqId`, `adrId`, `line`, `requestId`, `commit`, `ref`, `refs`, `date` |
| [repo-role.json](repo-role.json) | [example](repo-role.example.json), [cases](repo-role.cases.tsv) | A role file's header ([role](../docs/contracts/repo/role.md)) |
| [repo-kind.json](repo-kind.json) | [example](repo-kind.example.json), [cases](repo-kind.cases.tsv) | A task kind file's header ([kind](../docs/contracts/repo/kind.md)) |
| [repo-area.json](repo-area.json) | [example](repo-area.example.json), [cases](repo-area.cases.tsv) | An area file's header ([area](../docs/contracts/repo/area.md)) |
| [repo-request.json](repo-request.json) | [example](repo-request.example.json), [cases](repo-request.cases.tsv) | One message section of a request file ([request](../docs/contracts/repo/request.md)) |
| [repo-folder-agents.json](repo-folder-agents.json) | [example](repo-folder-agents.example.json), [cases](repo-folder-agents.cases.tsv) | A folder's `AGENTS.md` and `CLAUDE.md` ([folder-agents](../docs/contracts/repo/folder-agents.md)) |
| [repo-lesson.json](repo-lesson.json) | [example](repo-lesson.example.json), [cases](repo-lesson.cases.tsv) | A lesson tag, parsed with its line ([lesson](../docs/contracts/repo/lesson.md)) |
| [repo-verdict.json](repo-verdict.json) | [example](repo-verdict.example.json), [cases](repo-verdict.cases.tsv) | A review verdict line, parsed ([verdict](../docs/contracts/repo/verdict.md)) |
| [repo-land.json](repo-land.json) | [example](repo-land.example.json), [cases](repo-land.cases.tsv) | A land's commit lines, parsed ([land](../docs/contracts/repo/land.md)) |
| [repo-task.json](repo-task.json) | [example](repo-task.example.json), [cases](repo-task.cases.tsv) | A task file's header ([task](../docs/contracts/repo/task.md)) |
| [repo-adr.json](repo-adr.json) | [example](repo-adr.example.json), [cases](repo-adr.cases.tsv) | An ADR file's header ([ADR](../docs/contracts/repo/adr.md)) |
| [repo-poc.json](repo-poc.json) | [example](repo-poc.example.json), [cases](repo-poc.cases.tsv) | A POC card's header ([POC card](../docs/contracts/repo/poc.md)) |
| [repo-doc-status.json](repo-doc-status.json) | [example](repo-doc-status.example.json), [cases](repo-doc-status.cases.tsv) | A doc's status line, parsed ([doc status](../docs/contracts/repo/doc-status.md)) |
| [repo-chapter.json](repo-chapter.json) | [example](repo-chapter.example.json), [cases](repo-chapter.cases.tsv) | A history chapter's header ([chapter](../docs/contracts/repo/chapter.md)) |
| [repo-migration.json](repo-migration.json) | [example](repo-migration.example.json), [cases](repo-migration.cases.tsv) | A template migration's header; `$defs/version`, `X.Y.Z` ([migration](../docs/contracts/repo/migration.md)) |
| [repo-settings.json](repo-settings.json) | [example](repo-settings.example.json), [cases](repo-settings.cases.tsv) | `docs/conventions/settings.yaml`, whole; `repo contracts` also validates the file itself ([settings](../docs/contracts/repo/settings/README.md)) |
