# tools/repo/hooks — scripts the agents' tools call

| File | What it is |
|---|---|
| [guard-edit.sh](guard-edit.sh) | Claude Code's `PreToolUse` hook on edits (`.claude/settings.json`): reads the JSON on stdin, takes the file path, runs `repo guard` on it; exit 2 refuses the edit |
| [record-request.sh](record-request.sh) | `UserPromptSubmit` (`timeout` 5 s): runs `repo capture`, which writes one JSON file `{session_id, at, prompt}` to `repo-inbox/tmp/` in the git common dir (`O_EXCL`) and renames it into `repo-inbox/` (no lock, no commit, no record read), prints nothing, exits 0 always; on any failure the line goes to `repo-inbox.fallback.jsonl` beside it |
| [record-answers.sh](record-answers.sh) | `PostToolUse` on `AskUserQuestion` (`timeout` 5 s): runs `repo capture-answers`, which reads `tool_input.questions` and the answers from `tool_response.answers` (or `tool_input.answers`, or the response text) and stores each question with its header and every option's label and description, then the chosen answer and any notes, word for word, as one inbox message; prints nothing, exits 0 always; a line it cannot store, parse or understand goes to `repo-inbox.fallback.jsonl` (with no binary, the script appends the raw hook JSON there), and `repo request --flush` files it from there |
| [flush-requests.sh](flush-requests.sh) | `SessionStart` (startup, resume, clear, compact, fork): runs `repo request --flush`, which files the inbox into the request files and commits them; it also files `repo-inbox.fallback.jsonl` (a line's `prompt`, or the rendered answers of raw `AskUserQuestion` hook JSON; input that could not be parsed stays and the notice says to file it by hand); prints nothing, or a line naming `repo-inbox.fallback.jsonl` while lines in it could not be filed, and exits 0 |

The guard catches mistakes in Edit, Write and NotebookEdit only; shell writes are held by S-10 and S-14 at commit.

The capture skips a prompt that starts with `<task-notification>`, `<system-reminder>`, `<command-name>`, `<command-message>`, `<local-command-stdout>` or `<local-command-caveat>`: those are the harness's, not the owner's words.
