#!/bin/sh
root="${CLAUDE_PROJECT_DIR:-.}"
common=$(git -C "$root" rev-parse --path-format=absolute --git-common-dir 2>/dev/null)
bin="$root/tools/repo/target/own/repo"
[ -x "$bin" ] || bin="${common%/.git}/tools/repo/target/own/repo"
if [ -x "$bin" ]; then
    cd "$root" && "$bin" capture-answers 2>/dev/null
    exit 0
fi
data=$(cat)
printf '%s\n' "$data" >> "${common:-${TMPDIR:-/tmp}}/repo-inbox.fallback.jsonl" 2>/dev/null
exit 0
