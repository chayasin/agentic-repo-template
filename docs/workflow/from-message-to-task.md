# From the owner's message to a task

*Part of [Workflow — how work moves from an idea to `main`](README.md).*

## 1. When the owner says something

1. **It is captured first, with no agent turn, and filed soon after.** Claude Code's
   `UserPromptSubmit` hook runs `repo capture`: one JSON file `{session_id, at, prompt}` put in
   `repo-inbox/` in the git common dir, one file per message, written to `tmp/` and renamed in (no lock, no commit, nothing read). `repo request --flush`
   then files the inbox, under the records lock, into the session's file
   `records/requests/YYYY/MM/YYYY-MM-DD-<n>-<session>.md` (`YYYY-MM-DD-0-day.md` with no session that
   day) as a section `## R-YYYYMMDD-k · HH:MM` (UTC), the words word for word inside a fenced block
   longer than any backtick run in them, `k` from the file's `messages:` counter; it commits only the
   requests folder as `records: R-…`. Flush deletes exactly the files it committed, and on a failure none. Flush runs at
   SessionStart (startup, resume, clear, compact, fork), at the start of every record command and of
   `start` and `land`; `just request`, the words on its input, is capture plus flush. Tasks, questions
   and docs name a message by its ID, `R-20261130-4`. **Never in `human_review/`**: that folder is the
   owner's own.
2. **Sort it.** A point that says what the product must do is a requirement event first: `just want "<what>" R-… [--area a]`, `just change RQ-n R-… "<what>"`, `just drop RQ-n R-… "<why>"` (drops its open tasks, opens an undo task for each done one); tasks then name it, `just task M2 "<title>" --for RQ-n` ([requirements](../design/requirements.md)). Each point becomes one of: a question in [questions/](../../records/questions/README.md),
   made by `just ask` (needs a decision), an ADR (a decision made), a task in
   [records/tasks/](../../records/tasks/README.md) (work to do), or a change to a doc (a fact).
3. **Ask well.** A question carries what there is now, the options and what each changes, and a
   recommendation. Questions go in short rounds of at most four.
4. **Answers are recorded the same way**, then `just answer Q-n R-20261130-4 ...` closes the question and names where its
   answer went.

## 2. A task's life

**Step by step.** A task is cut into small steps that each work on their own, and the owner reviews each
step before the next one starts. Nothing big moves at once.

| Step | What happens | Who |
|---|---|---|
| 1. Defined | A file made by `just task M1 "<title>"`, in the folder its ID names (`records/tasks/d/0-999/0-99/`, [ADR-0009](../adr/0009-tasks-and-questions-are-filed-by-their-id.md)), where it stays: its ID, what it needs, where the result goes, the contract or spec it follows | agent or owner |
| 2. Claimed | `just start <ID> [type]` in the main checkout: `state: claimed` (🔨 on the lists), committed on `main`, and its branch opened in its own worktree ([§10](branches.md)) | coordinating session |
| 3. Contract first | If the task changes a contract or the spec, that doc (and its schema and fixtures) changes first, in the same branch | agent |
| 4. Built | In the task's worktree, never touching `records/` (S-14). Search for something to reuse first; then a failing test, then the code, no comments ([simple code](../conventions/simple-code.md)) | agent |
| 5. Checked | `just check`, all green | agent |
| 6. Pull request | Titled `<ID> <what it does>`; the body links the task and lists the checks | agent |
| 7. Reviewed | A review agent, opus, not the builder ([§9](code-review.md)); the builder fixes its findings on the same branch; the verdict is `just review <ID> approve\|changes "<notes>"`, a note on the head commit | review agent |
| 8. Landed | `just land <ID> "<result>"` by the coordinator, one land at a time ([§10](branches.md)); refused without an approval of the current head; rebased, checked, squashed onto `main`, the branch removed | coordinating session |
| 9. Closed | Done by `just land`: the task closed with its commit, the lists and `status.md` written, as `records: <ID> done`; the session's `## Now` updated | coordinating session |

An agent opens a pull request only when the owner has asked for that task; pushes follow the same
rule ([AGENTS.md rule 8](../../AGENTS.md)).

**Cutting a task into steps.** A step is one kind of change that works on its own and can be reviewed
in one sitting: one doc, one split or move, one contract, one module with its tests. A step that only
restructures (a split, a move) changes no meaning; the edits come in the next step. The task's file
names its steps as they are done, and the owner's word ("proceed") starts the next.

**Stacked branches.** When the task before it is not merged yet, the branch starts from that task's
branch, and its pull request is based on that branch. After the first is merged, the next is rebased
onto `main`.
