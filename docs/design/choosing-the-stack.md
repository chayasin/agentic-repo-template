# Choosing the product's stack: fastest first

*Status: proposed, 2026-11-30, asked by the owner in
R-20261130-6 and
R-20261130-7.
Used once, by task [D-2](../../records/tasks/2026/11/design-2-choose-the-stack.md), when a project starts from the
template; its result is an ADR, and this guide is then superseded by it. The template's own tools are
Rust whatever is chosen here ([tadr-8](../adr/template/tadr-8-the-repo-s-tools-are-rust-the-product-s-stack-is-the-project-s.md)).*

## The rule

For each part, **take the fastest choice in the list, and move down only for a named reason** the
faster one cannot meet: a library that exists only below, a platform it cannot run on, a team that
must maintain it. The reason goes in the ADR. "Faster" means at run time first, then the speed of the
tools (build, install, test) that agents run hundreds of times a day.

## The lists

| Part | 1st | 2nd | 3rd | Then |
|---|---|---|---|---|
| Backend, service, CLI | **Rust** (axum, tokio, sqlx) | **Go** (net/http, chi) | **Bun** with TypeScript (Hono, Elysia) | Python, with the tools below, when its libraries are the point (ML, data) |
| Web front end | **SolidJS** (SolidStart, Vite) | Svelte (SvelteKit) | React (Vite), for a library only React has | — |
| Desktop app | Tauri (Rust, with the web front end above) | — | Electron, for an API Tauri lacks | — |
| Mobile | the platform's own (Swift, Kotlin) | — | React Native, for one code base | — |
| Database | SQLite (one machine) | PostgreSQL (many writers, a server) | — | a document or key-value store, for a named need |
| JavaScript runtime and packages | Bun | — | Node with pnpm | — |
| Python packages, versions, tools | **uv** (in place of pip, venv, pyenv) | — | — | ruff for lint and format, in place of flake8 and black |
| Lint and format | the language's own fast tools: clippy and rustfmt; `gofmt` and `go vet`; Oxlint and oxfmt; ruff | — | — | ESLint or Prettier only for a rule the fast tool lacks |

## When the faster choice cannot be used

Name it in the ADR; for example:

- The project must use an engine or SDK that has no Rust or Go binding (a scripting runtime, a
  vendor SDK in one language): take the first language the SDK supports.
- It extends an existing code base: its language, unless the ADR moves it.
- The team who will keep it cannot read Rust: Go, then Bun.
- A part runs in the browser only: TypeScript is the only choice there; the list above is for its
  framework.

## What D-2 writes

One ADR, "The stack", with a row per part: the choice, the reason it is not the one above it, and its
checks (the lint, the format, the tests) as rows in [workflow §3](../workflow/checks-and-done.md) and
recipes in the `justfile`. The language's own rules become a
conventions file of the project's. The template carries none: a project that picks TypeScript brings
its rules (strict types, no `any`, named exports, the test and format tools) and their checks back
into the conventions and the `justfile`, as Rust's already are. Then [code structure](code-structure.md)
gets its parts (D-3).
