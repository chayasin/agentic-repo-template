#!/bin/sh
root="${CLAUDE_PROJECT_DIR:-.}"
common=$(git -C "$root" rev-parse --path-format=absolute --git-common-dir 2>/dev/null)
bin="$root/tools/repo/target/own/repo"
[ -x "$bin" ] || bin="${common%/.git}/tools/repo/target/own/repo"
[ -x "$bin" ] && cd "$root" && "$bin" request --flush
exit 0
