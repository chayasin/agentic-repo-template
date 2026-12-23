---
name: poc
description: "Answers one question with code fenced in poc/, judged against a measure set before any code."
steps:
  - { role: researcher, gate: just check }
  - { role: builder, gate: just check }
  - { role: judge, gate: just review }
  - { role: coordinator, gate: just land }
sections: [Question]
---
# poc

A proof of concept, the second track's code ([POC workflow](../poc.md)). The researcher shapes the
card: question, measure, appetite, `expires`. One builder or more attempt it in `poc/<id>-<slug>/`.
The judge, on opus and having built nothing, reruns `run`, compares to the
measure and writes the verdict. The coordinator lands it.
