---
name: goal
description: "Groups tasks under one outcome; done when its last child lands."
steps:
  - { role: coordinator, gate: just done }
---
# goal

A goal is built by its children, never by itself ([headers](../../conventions/headers.md)). The
coordinator moves tasks under it with `just parent` and closes it with `just done` when the last
child lands; a retro is due then ([retro procedure](../retro.md)).
