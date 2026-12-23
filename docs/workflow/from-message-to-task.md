# From the owner's message to a task

*Part of [Workflow — how work moves from an idea to `main`](README.md).*

## 1. When the owner says something

1. **It is captured first, with no agent turn, and filed soon after.** Claude Code's
   `UserPromptSubmit` hook runs `repo capture`: one JSON file `{session_id, at, prompt, by}` put in
   `repo-inbox/` in the git common dir, one file per message, written to `tmp/` and renamed in (no lock, no commit, nothing read). `repo request --flush`
   then files the inbox, under the records lock, into the session's file
   `records/requests/YYYY/MM/YYYY-MM-DD-<n>-<session>.md` (`YYYY-MM-DD-0-day.md` with no session that
   day) as a section `## msg-YYYYMMDD-k · HH:MM · hook` (UTC; `hand` for `just request`, 2026-12-19, design-86), the words word for word inside a fenced block
   longer than any backtick run in them, `k` from the file's `messages:` counter; it commits only the
   requests folder as `records: msg-…`. Flush deletes exactly the files it committed, and on a failure none. Flush runs at
   SessionStart (startup, resume, clear, compact, fork), at the start of every record command and of
   `start` and `land`; `just request`, the words on its input, is capture plus flush. Tasks, questions
   and docs name a message by its ID, `msg-20261130-4`. **Never in `human_review/`**: that folder is the
   owner's own.
2. **Sort it.** A point that says what the product must do is a requirement event first: `just want "<what>" msg-… [--area a]`, `just change req-n msg-… "<what>"`, `just drop req-n msg-… "<why>"` (drops its open tasks, opens an undo task for each done one); tasks then name it, `just task M2 "<title>" --kind feat --for req-n` ([requirements](../design/requirements.md)). Each point becomes one of: a question in [questions/](../../records/questions/README.md),
   made by `just ask` (needs a decision), an ADR (a decision made), a task in
   [records/tasks/](../../records/tasks/README.md) (work to do), or a change to a doc (a fact).
3. **Ask well.** A question carries what there is now, the options and what each changes, and a
   recommendation. Questions go in short rounds of at most four.
4. **Answers are recorded the same way**, then `just answer question-n msg-20261130-4 ...` closes the question and names where its
   answer went.

## 2. A task's life

**Step by step.** A task is cut into small steps that each work on their own, and the owner reviews each
step before the next one starts. Nothing big moves at once.

| Step | What happens | Who |
|---|---|---|
| 1. Defined | A file made by `just task M1 "<title>" --kind <kind> [--parent <goal>] --body [--claim] < brief`, one commit, dated `opened`, filed `records/tasks/YYYY/MM/<id>-<slug>.md` by that day ([tadr-15](../adr/template/tadr-15-records-are-filed-by-the-day-they-opened-ids-are-kind-words.md)), where it stays: its ID (the kind's word and one number, `feat-102`), what it needs, where the result goes, the contract or spec it follows, and `## Acceptance` (below) | agent or owner |
| 2. Claimed | `--claim` above, or `just start <ID>` in the main checkout: `state: claimed` (🔨 on the lists) and `started` dated, committed on `main`, and its branch opened in its own worktree ([§10](branches.md)); a task already claimed is not claimed twice | coordinating session |
| 3. Contract first | If the task changes a contract or the spec, that doc (and its schema and fixtures) changes first, in the same branch | agent |
| 4. Built | In the task's worktree, never touching `records/` (S-14). Search for something to reuse first; then a failing test, then the code, no comments ([simple code](../conventions/simple-code.md)) | agent |
| 5. Checked | `just check`, all green | agent |
| 6. Pull request | Titled `<ID> <what it does>`; the body links the task and lists the checks | agent |
| 7. Reviewed | One review agent, not the builder, its model by the change's risk ([§9](code-review.md), [§11](flow-profiles.md)); the builder fixes its findings on the same branch, and a second round reads only those; the verdict is `just review <ID> approve\|changes "<notes>"`, a note on the head commit | review agent |
| 8. Landed | `just land <ID> "<result>"` by the coordinator, one land at a time ([§10](branches.md)); refused without an approval of the current head; rebased, checked, squashed onto `main`, the branch removed | coordinating session |
| 9. Closed | Done by `just land` (refused for a goal with open tasks), in the squash commit itself: the task's result line, the lists and `status.md` (a hotfix, picked after, closes in `records: <ID> done`); `just done <ID> "<result>"` only for a task that lands nothing; the session's `## Now` updated | coordinating session |

**Acceptance lines.** A task's `## Acceptance` lists what must hold when it is done, one line each, a
test or command that shows it or a fact to look at ("`just flow` prints the level", "no doc over 150
lines"). The builder checks each before review and says so; the reviewer starts from them
([§9](code-review.md)). A task with none is a brief too vague to review.

An agent opens a pull request only when the owner has asked for that task; pushes follow the same
rule ([AGENTS.md rule 8](../../AGENTS.md)).

**Cutting a task into steps.** A step is one kind of change that works on its own and can be reviewed
in one sitting: one doc, one split or move, one contract, one module with its tests. A step that only
restructures (a split, a move) changes no meaning; the edits come in the next step. The task's file
names its steps as they are done, and the owner's go-ahead starts the next.

**Stacked branches.** When the task before it is not merged yet, the branch starts from that task's
branch, and its pull request is based on that branch. After the first is merged, the next is rebased
onto `main`.

*2026-12-19, docs-103: IDs are words (`feat-102`, `question-4`, `req-12`, `msg-…`) and records are filed by date, as [tadr-15](../adr/template/tadr-15-records-are-filed-by-the-day-they-opened-ids-are-kind-words.md) says; the old forms (`D-61`, `Q-4`, `RQ-12`, `R-…`) are read, never written. The range folders (`records/tasks/d/0-999/`) are gone since 59ef202.*
