# Roles, kinds and workflows as files

*Part of [Phase 2](README.md), piece 2. Today's roles: [conventions §10](../../conventions/context.md).*

## The short answer

Every adaptable system studied keeps **one file per item, found by its folder**, with frontmatter
that routes and validates ([reference](../../reference/adaptive/templates.md)): Claude Code agents,
skills, Kiro steering, Kubernetes CRDs. Adding one adds a file and edits no shared file, so a project's
additions and the template's updates merge cleanly. Here, a role and a task kind become such files, and
the tools read them instead of constants.

## Roles: `docs/roles/<role>.md`

```yaml
name: builder
description: Builds one task, code or docs, in its own worktree. Use when a task is ready to build.
model: sonnet
tools: [Read, Edit, Write, Bash, Grep, Glob]
reads: [docs/workflow/agents.md, docs/design/code-structure.md, docs/conventions/code.md]
readsWhen: { "a contract changes": [docs/workflow/checks-and-done.md] }
areas: []
```

The body is the role's **brief lines**, moved from [agents.md](../../workflow/agents.md#every-briefs-lines),
each with its lesson tag: `- Stream a large file, never load one whole. (lesson-2; why: design-52; look again: 2027-06-30)`.

- **One home** for the model and the reading list; today the model is in the §10 table and in the
  agent file.
- `just lists` generates `docs/roles/README.md` (the table §10 is today) and the thin
  `.claude/agents/<role>.md` files, so Claude Code, Cursor and Codex read the same role.
- `just context <ID> <role>` reads the role's file; `context/alias.rs` (four names in Rust) is deleted.
- A specialised agent is one new file, `areas:` naming where it works ([long-running](long-running.md#1-areas)).

## Task kinds: `docs/workflow/kinds/<kind>.md`

A kind says how a task of that kind moves: its steps, each a role and a gate, and what its body must hold.

```yaml
name: feature
letter: F
branchType: feature
steps:
  - { role: builder, gate: just check }
  - { role: reviewer, gate: just review }
  - { role: coordinator, gate: just land }
sections: [Done when]
```

- The template ships `feature`, `fix`, `docs`, `research`, `poc` ([tracks](tracks.md)), `retro`
  ([loop](loop.md)) and `upgrade` ([long-running](long-running.md#6-upgrades)); `feature` is today's path, unchanged.
- **A task's ID word is its kind**, not its milestone, so milestones are unbounded; the words and the
  old IDs: [IDs](../../../tools/repo/docs/contracts/repo/ids.md), [long-running §2](long-running.md#2-letters-from-kinds).
- A task's header gains `kind:` (default `feat`); `just task … --kind research` sets it; `just start`
  takes the branch type from it, so `workTypes` and the `"feature"` default in Rust fold into the kinds.
- **Gates are named leaves**: a gate is a recipe the justfile has. A kind orders them, never invents one,
  as Backstage templates call registered actions by name.
- A kind's steps are its workflow. A separate workflow file waits until two kinds share one.

## States

`tasks.states` stays a list, but the five core states keep their meaning in Rust (`open`, `claimed`,
`blocked`, `done`, `dropped`). A project may add a state that behaves as a core one:
`{ name: waiting-uat, like: blocked }`. The literals in `branch/*`, `lists/*` and the checks go through
one function that answers "is this like claimed?".

## Checked

The structure check reads the role and kind files as it reads record headers (S-5): each kind's
roles exist, each gate is a justfile recipe, each model is one of `models` in the settings, each `reads` path
resolves (S-6). A bad file fails like a bad header.

## Cost

Rust: `role.rs` reads files, `alias.rs` goes, the state helper, `kind:` in the task header and in
`just start`, two generated views. Docs: §10 becomes a link to `docs/roles/`, the brief lines move into
the role files. Medium; the tests hold today's behaviour before the change.

*2026-12-19, docs-103: a task's ID word is its kind (`feat-102`), the default kind is `feat`, and a lesson's ID is `lesson-<n>` ([IDs](../../../tools/repo/docs/contracts/repo/ids.md)); the examples above follow.*
