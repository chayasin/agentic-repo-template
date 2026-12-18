# tests/record — the record commands, end to end

Each test makes a temporary git repo with the real settings and generated lists, runs the binary with git's own settings neutral, and checks the files written and the commit made.

| File | What it is |
|---|---|
| [main.rs](main.rs) | The test crate: its modules |
| [support.rs](support.rs) | The repo, the binary run with and without stdin, git |
| [answers.rs](answers.rs) | `capture-answers` filing the question tool's questions and chosen answers from the response or the input, and its hook script exiting 0 |
| [slugs.rs](slugs.rs) | A 300-character title: the file name's slug is cut at a word, the header keeps the title |
| [fallback.rs](fallback.rs) | The fallback inbox: put back on a failed flush, a late line kept, a leftover private copy folded in, the notice |
| [fast.rs](fast.rs) | `just check all <message>` runs only the structure check when every staged path is a record, and all of it otherwise |
| [requests.rs](requests.rs) | `request`: a message appended to its session's file word for word, the maps and the commit; the hook's JSON, and a main that is not clean; empty words refused |
| [repeats.rs](repeats.rs) | `request` refuses words identical to one of the last five messages, filed or waiting; `--again` records a real repeat; the hook records it and exits 0 |
| [tasks.rs](tasks.rs) | `task` and `done`: the header, the closing, the refusals |
| [filing.rs](filing.rs) | Tasks and questions filed by ID: the next ID across ranges, `done` finding a nested file, S-3 and S-5 on placement and letter, S-16, paged lists, `file-by-id` |
| [questions.rs](questions.rs) | `ask` and `answer` with the owner's recorded message |
| [sessions.rs](sessions.rs) | `session` carrying the Now, `adr` on a branch committing nothing, refusal off `main` or when dirty |
| [requirements.rs](requirements.rs) | `want`, `change`, `drop`, `task --for`: the record and its history, `met`, the undo task naming the commit, `req` and `reqs` |
| [s15.rs](s15.rs) | S-15: a bad citation or date, a header off the last event, open or un-undone tasks of a dropped requirement, `for` and `undoes` naming nothing, an edited history |
| [publish.rs](publish.rs) | No commit yet refuses and keeps the records; the first `want` maps `requirements/`; harness prompts are not captured |
