---
id: "design-1"
alias: "D-1"
milestone: "M1"
state: "open"
title: "Fill in the template"
result: ["AGENTS.md","README.md","docs/principles.md","docs/roadmap.md"]
from: []
blocked_by: []
next: 1
opened: "2026-11-30"
kind: "design"
---
# design-1 — Fill in the template

Turn the template into this project. First, README's start steps: the first commit (`git add -A`, a
message with `Owner-Approved: <who, or the request>`, S-10) before any `just` record command. Then,
each reviewed before the next:

1. The owner writes the idea in `human_review/initialize_scope.md`.
2. Every `{{…}}`: `grep -rn '{{' AGENTS.md README.md docs human_review` lists them; the name, the
   account, the ports, the spelling.
3. `docs/conventions/settings.yaml`: the milestones (`tasks.milestones`, and the lists in
   `records/tasks/` and `docs/roadmap.md` to match), the root files, the owner's paths.
4. `docs/principles.md`: the hard rules from the scope note, each with its check; the owner accepts.
5. `docs/roadmap.md`: what each milestone must prove.
6. `README.md`: the "Starting a project from this template" section deleted.
7. `LICENSE`: keep MIT with the project's own copyright holder, or replace it with the project's licence.
