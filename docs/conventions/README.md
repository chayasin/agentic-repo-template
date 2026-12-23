# Conventions — how code, files and docs are written

*Status: accepted, 2026-11-30, carried from the template. Every rule here is checked by a tool once
code exists; the check is named beside the rule. A rule with no check is a gap to close. Where each
part's code goes: [code structure](../design/code-structure.md).*

## 1. The repository

```
AGENTS.md, CLAUDE.md, README.md
human_review/      the owner's own folder: read only; edits need the owner's permission
docs/              status, principles, architecture, roadmap, conventions, workflow
  adr/ design/ reference/, and contracts/ spec/ once there is a first
records/           requests/ (the owner's words), questions/, tasks/, sessions/
tools/             the repo's own tools
```

A folder is created with its first real file, never empty "for later". The code's own folders are
named in [code structure](../design/code-structure.md) and the AGENTS.md map.

## The parts

| File | Holds |
|---|---|
| [code.md](code.md) | §2 Names · §3 No comments · §5 Tests · §6 Dependencies · §7 Commits and pull requests: the rules for any language |
| [docs.md](docs.md) | §8 Docs: the kinds of file, the status line, names, IDs and links, writing, quoting the owner, tables and diagrams, folder maps, length and splitting, generated lists |
| [simple-code.md](simple-code.md) | §9 Simple code: the owner's rules (short, plain, no comments, less code, modular, reuse), their checks and numbers |
| [context.md](context.md) | §10 What each agent reads: a link to the role files in [docs/roles/](../roles/README.md), a task's prompt |
| [headers.md](headers.md) | The YAML header of each kind of file, and its fields |
| [settings.yaml](settings.yaml) | The values of the conventions that tools read: lengths, names, places, milestones, statuses, retired words, allowed imports, exceptions. One edit changes a convention |
