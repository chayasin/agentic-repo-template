---
name: retro
description: "Reads the hard signals since the last retro and proposes at most three small changes."
steps:
  - { role: retro, gate: just done }
---
# retro

The loop's task ([retro procedure](../retro.md)). The retro reads verdict lines, land lines,
reverts and the lessons list, names the themes, opens a task or a question for each proposal, and
closes with its report as the result, "nothing" when no hard signal came. It builds none of them.
