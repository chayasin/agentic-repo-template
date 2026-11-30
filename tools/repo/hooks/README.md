# tools/repo/hooks — scripts the agents' tools call

| File | What it is |
|---|---|
| [guard-edit.sh](guard-edit.sh) | Claude Code's `PreToolUse` hook on edits (`.claude/settings.json`): reads the JSON on stdin, takes the file path, runs `repo guard` on it; exit 2 refuses the edit |
| [record-request.sh](record-request.sh) | `UserPromptSubmit` (`timeout` 5 s): runs `repo capture`, which writes one JSON file `{session_id, at, prompt}` to `repo-inbox/tmp/` in the git common dir (`O_EXCL`) and renames it into `repo-inbox/` (no lock, no commit, no record read), prints nothing, exits 0 always; on any failure the line goes to `repo-inbox.fallback.jsonl` beside it |
| [flush-requests.sh](flush-requests.sh) | `SessionStart` (startup, resume, clear, compact, fork): runs `repo request --flush`, which files the inbox into the request files and commits them; prints nothing, or a line naming `repo-inbox.fallback.jsonl` while that file has content, and exits 0 |

The guard catches mistakes in Edit, Write and NotebookEdit only; shell writes are held by S-10 and S-14 at commit.

The capture skips a prompt that starts with `<task-notification>`, `<system-reminder>`, `<command-name>`, `<command-message>`, `<local-command-stdout>` or `<local-command-caveat>`: those are the harness's, not the owner's words.
