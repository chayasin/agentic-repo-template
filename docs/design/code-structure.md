# Code structure — the parts, their jobs, and who may import whom

*Status: draft, 2026-11-30, from the template: written when the stack is chosen (task D-3). The import
table is enforced by S-12 from [settings.yaml](../conventions/settings.yaml) `imports`.*

## The parts

| Part | Folder | Job | May import |
|---|---|---|---|
| The repo's tools | `tools/repo/` | The index, the checks, the lists, the record and branch commands ([tools/repo](../../tools/repo/README.md)) | nothing |
| {{core}} | {{`packages/core/`}} | {{pure logic, no I/O}} | {{nothing}} |
| {{app}} | {{`apps/web/`}} | {{what the user runs}} | {{`packages/core`}} |

## The rules of the tree

1. Each part is one folder with a `README.md` (its job, its modules), its manifest, and `src/`, one
   file per module, its test beside it.
2. A part is imported only through its entry file, by its package name (`@repo/<name>`); never a deep
   path. Apps never import each other.
3. The arrows point one way: the table above, copied as data into `imports.allowed` in the settings,
   is the one list of allowed imports. A new arrow is a row here and a line there, in the same change.
4. A part is created with its first code, never empty for later.
