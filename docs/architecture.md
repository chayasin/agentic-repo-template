# Architecture — how the parts fit

*Status: draft, 2026-11-30, from the template: written in M1. Where each part's code goes and who may
import whom: [code structure](design/code-structure.md).*

## The parts

```mermaid
flowchart LR
  user["The user"] --> a["{{part A}}"]
  a --> b["{{part B}}"]
```

| Part | Job | Talks to | Contract |
|---|---|---|---|
| {{part A}} | {{one line}} | {{part B}} | {{docs/contracts/…}} |

## The data flow

{{What data exists, where it is made, where it goes, where it is kept, and what may never leave.}}

## Open questions

{{Each with its question in [records/questions/](../records/questions/README.md).}}
