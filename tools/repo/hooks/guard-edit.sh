#!/bin/sh
root="${CLAUDE_PROJECT_DIR:-.}"
path=$(sed -nE '/"(file_path|notebook_path)" *: *"/{s/.*"(file_path|notebook_path)" *: *"([^"]*)".*/\2/p;q;}')
[ -n "$path" ] || exit 0
case "$path" in
*'\'*)
    echo "guard: refused, the file path has an escape (backslash) the hook cannot read safely" >&2
    exit 2
    ;;
esac
bin="$root/tools/repo/target/own/repo"
if [ ! -x "$bin" ]; then
    common=$(git -C "$root" rev-parse --path-format=absolute --git-common-dir 2>/dev/null)
    bin="${common%/.git}/tools/repo/target/own/repo"
fi
if [ ! -x "$bin" ]; then
    case $(printf '%s' "$path" | tr '[:upper:]' '[:lower:]') in
    */human_review/* | human_review/*)
        echo "guard: refused, $path is the owner's own folder, and there is no repo binary; run just tools" >&2
        exit 2
        ;;
    esac
    echo "guard: no repo binary, only human_review/ is checked; run just tools" >&2
    exit 0
fi
cd "$root" && exec "$bin" guard "$path"
