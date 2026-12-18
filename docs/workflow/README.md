# Workflow — how work moves from an idea to `main`

*Status: accepted, 2026-11-30, carried from the template; 2026-11-30, §10 branches and releases added
by ADR-0006, accepted; 2026-11-30, §4 an API's contract is its OpenAPI file.*

## The whole path

```mermaid
flowchart LR
  msg["The owner's message"] --> hr["records/requests/ file, quoted word for word"]
  hr --> q["questions/: what needs a decision"]
  q --> adr["ADR: the decision"]
  hr --> task["tasks/: a task with an ID"]
  adr --> task
  task --> contract["Contract or spec changed first"]
  contract --> branch["just start: type/id-slug, own worktree"]
  branch --> checks["just check passes"]
  checks --> pr["Pull request"]
  pr --> agentreview["A review agent: findings fixed"]
  agentreview --> merge["just land: squashed onto main, by the coordinator"]
  merge --> close["just land closes the task; just release tags"]
```

## The parts

| File | Holds |
|---|---|
| [from-message-to-task.md](from-message-to-task.md) | 1. When the owner says something · 2. A task's life |
| [checks-and-done.md](checks-and-done.md) | 3. The checks · 4. Changing a contract · 5. Definition of done |
| [agents.md](agents.md) | 6. Agents: each role's lines for a brief, long jobs, builds and disk; scripts over steps |
| [changing-docs-and-tree.md](changing-docs-and-tree.md) | 7. When a doc changes · 8. When the tree changes |
| [code-review.md](code-review.md) | 9. Code review: a review agent, what it checks, in order; a finding |
| [branches.md](branches.md) | 10. Branches, releases by tag, hotfixes, and what deploys to dev, uat and prod |
