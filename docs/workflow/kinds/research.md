---
name: research
description: "Answers a question with sources: findings in docs/reference/ or docs/design/, reviewed, landed."
steps:
  - { role: researcher, gate: just check }
  - { role: reviewer, gate: just review }
  - { role: coordinator, gate: just land }
---
# research

The second track, without code ([tracks](../../design/adaptive/tracks.md#research-without-a-poc)).
The researcher writes the findings with their sources until `just check` passes; a reviewer checks a
sample of the sources and every number against its data; the coordinator lands it. A decision found
is a proposed ADR. When the answer needs code, it is a `poc` instead.
