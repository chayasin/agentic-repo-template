# Conventions: code

*Part of [Conventions](README.md), sections 2, 3, 5, 6 and 7: the rules for any language. The
language's own rules, §4, are a project's own, added when it picks its stack ([choosing the stack](../design/choosing-the-stack.md)).*

## 2. Names

| Thing | Rule | Example |
|---|---|---|
| Folders and files | lowercase kebab-case, unless the language requires otherwise | `screen-frame.ts`, `report-data.md` |
| Packages | `@{{scope}}/<name>`, the scope set in [settings.yaml](settings.yaml) `imports.scope` | `@repo/core` |
| Values and functions | the language's own case; a verb for a function | `cutArea`, `startMarking` |
| Types and components | PascalCase | `Mark`, `MarkPanel` |
| Contract fields (JSON) | camelCase | `formatVersion`, `durationMs` |
| Message types | `<area>/<verb>` | `marking/start` |
| Tests | a sentence of what must hold | `a box over a list says how many items it holds` |
| IDs | `<word>-<n>` lower case: `adr-15`, `question-4`, `req-12`, `feat-102` (a task's kind), `msg-…`; `S-n` for checks; never reused (2026-12-19, tadr-15: words replace `ADR-NNNN`, `Q-n`, `D-n`/`B-n`/`L-n`) | |

Units go in the name when a number has one: `durationMs`, `widthPx`.

## 3. No comments ([tadr-3](../adr/template/tadr-3-code-carries-no-comments.md))

No comments of any kind in source code: no line, block or doc comments, no commented-out code, no
`TODO`, no comment that silences a check. Names, types and tests carry the meaning; the why lives in
ADRs and design docs; promises live in `docs/contracts/`. Generated code lives in `generated/` folders
instead of carrying a header. **Check:** [tools/repo](../../tools/repo/README.md) `check` parses
every Rust source file, and scans the `justfile` and every `.yml`, `.yaml` and `.sh` file for a `#` comment
(a first-line shebang, and a `#` in quotes or in `{{…}}`, are not comments), and fails on any; a project adds
the same check for its language.

## 5. Tests

- Every contract's schema has **an example and its cases** beside it in `contracts/`: `<schema>.example.json` must pass, each row of `<schema>.cases.tsv`, applied to the example, must fail unless it says `accepted` ([format](../../tools/repo/docs/contracts/README.md#the-cases-file)); every implementation of
  the contract runs the same example and cases and must agree.
- Unit tests sit beside the file they test. End-to-end tests run the real app.
- A test's name says what must hold; one behaviour per test.
- A bug fix starts with a test that fails.

## 6. Dependencies

- Each new dependency is named in the pull request with why it is needed and what it adds (size,
  licence, what it may reach). Less is safer.
- Versions are pinned by the lockfile, committed.

## 7. Commits and pull requests ([tadr-2](../adr/template/tadr-2-a-branch-and-a-pull-request-per-task.md))

- Branch: `<type>/<task id>-<slug>`, lowercase (`feature/feat-102-core-render`), made by `just start`;
  release and hotfix branches and tags in [workflow §10](../workflow/branches.md).
- Pull request title, which becomes the squash commit: `<TASK ID> <what it does, imperative>`.
- The pull request body: the task's link, what changed, the checks run, the screens touched.
- A commit that moves a record carries `Tree-Move: <task>` (S-9); one that touches the owner's folder
  carries `Owner-Approved: <request>` (S-10).
