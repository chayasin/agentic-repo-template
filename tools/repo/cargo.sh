#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
dir="${CARGO_TARGET_DIR:-$here/target}"
mkdir -p "$dir"
sources() {
    cd "$here"
    { printf '%s\n' Cargo.toml Cargo.lock rust-toolchain.toml clippy.toml; find src tests -type f; } | LC_ALL=C sort
}
mkdir -p "$here/target/own"
touch "$here/target/own/.start"
want=$({ printf '%s\n' "$here"; sources | while read -r f; do printf '%s\n' "$f"; cat "$here/$f"; done; } | shasum -a 256 | cut -d' ' -f1)
lock="$dir/.worktree-lock"
waited=0
nopid=0
until mkdir "$lock" 2>/dev/null; do
    holder=$(cat "$lock/pid" 2>/dev/null || true)
    if [ -z "$holder" ]; then
        nopid=$((nopid + 1))
        if [ "$nopid" -ge 4 ]; then
            rm -rf "$lock"
            nopid=0
        fi
    else
        nopid=0
        if ! kill -0 "$holder" 2>/dev/null; then
            rm -rf "$lock"
            continue
        fi
    fi
    [ "$waited" -lt 900 ] || { echo "cargo.sh: waited 15 minutes for $lock" >&2; exit 1; }
    sleep 1
    waited=$((waited + 1))
done
trap 'rm -rf "$lock"' EXIT INT TERM
echo $$ > "$lock/pid"
if [ "$(cat "$dir/source-hash" 2>/dev/null || true)" != "$want" ]; then
    rm -f "$dir/source-hash"
    sources | while read -r f; do touch "$here/$f"; done
fi
cd "$here"
cargo "$@"
echo "$want" > "$dir/source-hash"
if [ "${1:-}" = build ] && [ -x "$dir/release/repo" ]; then
    mkdir -p "$here/target/own"
    cmp -s "$dir/release/repo" "$here/target/own/repo" || { cp "$dir/release/repo" "$here/target/own/repo.new" && mv -f "$here/target/own/repo.new" "$here/target/own/repo"; }
    touch -r "$here/target/own/.start" "$here/target/own/repo"
fi
