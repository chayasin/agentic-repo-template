export PATH := env_var('HOME') + "/.cargo/bin:" + env_var('PATH')
export CARGO_TARGET_DIR := `common=$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null); case "$common" in */.git) echo "${common%/.git}/tools/repo/target";; *) echo "$PWD/tools/repo/target";; esac`
repo := "tools/repo/target/own/repo"

setup:
    tools/repo/cargo.sh build --release --quiet
    rm -f .git/hooks/pre-commit
    printf '#!/bin/sh\ni="${GIT_INDEX_FILE:-}"; case "$i" in ""|/*) ;; *) i="$PWD/$i";; esac\nexec env -u GIT_DIR -u GIT_INDEX_FILE -u GIT_WORK_TREE -u GIT_PREFIX REPO_COMMIT_INDEX="$i" just check all "$1"\n' > .git/hooks/commit-msg
    chmod +x .git/hooks/commit-msg

tools:
    @own="{{repo}}"; if [ -x "$own" ] && [ -z "$(find tools/repo/src tools/repo/tests tools/repo/Cargo.toml tools/repo/Cargo.lock tools/repo/rust-toolchain.toml tools/repo/clippy.toml -newer "$own" -type f -print -quit)" ]; then exit 0; fi; tools/repo/cargo.sh build --release --quiet

index: tools
    @"{{repo}}" index

[positional-arguments]
find words *filters: tools
    @words="$1"; shift; "{{repo}}" find "$words" "$@"

[positional-arguments]
related target *flags: tools
    @target="$1"; shift; "{{repo}}" related "$target" "$@"

[positional-arguments]
context id role="": tools
    @if [ -n "$2" ]; then "{{repo}}" context "$1" "$2"; else "{{repo}}" context "$1"; fi

[positional-arguments]
symbol name: tools
    @"{{repo}}" symbol "$1"

[positional-arguments]
sql query *flags: tools
    @"{{repo}}" sql "$@"

test:
    @cd tools/repo && ./cargo.sh test --release --quiet

[positional-arguments]
check part="all" message="":
    @just tools && "{{repo}}" cached "$@"

[private]
[positional-arguments]
check-run part="all" message="":
    @fast=no; if [ "$1" = "all" ] && [ -n "$2" ] && just tools && "{{repo}}" tool-untouched 2>/dev/null; then fast=yes; fi; if [ "$1" = "changed" ] && just tools && "{{repo}}" tool-untouched --since "${2:-main}" 2>/dev/null; then fast=yes; fi; if { { [ "$1" = "all" ] || [ "$1" = "changed" ]; } && [ "$fast" = "no" ]; } || [ "$1" = "rust" ]; then cd tools/repo && cargo fmt --check && ./cargo.sh clippy --release --quiet --all-targets -- -D warnings && ./cargo.sh test --release --quiet && ./cargo.sh build --release --quiet; fi
    @if [ "$1" = "all" ] || [ "$1" = "changed" ] || [ "$1" = "contracts" ]; then just tools && "{{repo}}" contracts; fi
    @if [ "$1" = "slow" ]; then cd tools/repo && ./cargo.sh test --release --quiet -- --ignored; fi
    @if [ "$1" = "all" ] || [ "$1" = "changed" ] || [ "$1" = "structure" ]; then just tools && if [ "$1" != "changed" ] && [ -n "$2" ]; then "{{repo}}" check --message "$2"; else "{{repo}}" check; fi; fi

[positional-arguments]
commit file:
    just lists
    git add -A
    just check all "$1"
    git commit --no-verify -F "$1"

[positional-arguments]
move from to: tools
    @{{repo}} move "$1" "$2"

[positional-arguments]
split doc: tools
    @{{repo}} split "$1"

[positional-arguments]
next *n: tools
    @"{{repo}}" next "$@"

lists: tools
    @"{{repo}}" lists

stale: tools
    @"{{repo}}" stale

[positional-arguments]
progress *args: tools
    @"{{repo}}" progress "$@"

[positional-arguments]
request *flags: tools
    @"{{repo}}" request "$@"

[positional-arguments]
adr title *flags: tools
    @"{{repo}}" adr "$@"

[positional-arguments]
ask title: tools
    @"{{repo}}" ask "$1"

[positional-arguments]
answer id request answer went_to: tools
    @"{{repo}}" answer "$1" "$2" "$3" "$4"

[positional-arguments]
task milestone title *flags: tools
    @"{{repo}}" task "$@"

[positional-arguments]
parent goal *ids: tools
    @"{{repo}}" parent "$@"

migrate-tracking: tools
    @"{{repo}}" migrate-tracking

[positional-arguments]
want what request *flags: tools
    @"{{repo}}" want "$@"

[positional-arguments]
change id request what: tools
    @"{{repo}}" change "$1" "$2" "$3"

[positional-arguments]
drop id request why: tools
    @"{{repo}}" drop "$1" "$2" "$3"

[positional-arguments]
req id: tools
    @"{{repo}}" req "$1"

[positional-arguments]
reqs *flags: tools
    @"{{repo}}" reqs "$@"

[positional-arguments]
done id result: tools
    @"{{repo}}" done "$1" "$2"

[positional-arguments]
session slug title: tools
    @"{{repo}}" session "$1" "$2"

[positional-arguments]
start id: tools
    @"{{repo}}" start "$1"

[positional-arguments]
hotfix id line: tools
    @"{{repo}}" hotfix "$1" "$2"

[positional-arguments]
land id result: tools
    @"{{repo}}" land "$1" "$2"

[positional-arguments]
review id verdict notes="": tools
    @"{{repo}}" review "$1" "$2" "$3"

[positional-arguments]
reapprove id why: tools
    @"{{repo}}" reapprove "$1" "$2"

[positional-arguments]
release version: tools
    @"{{repo}}" release "$1"

[positional-arguments]
abandon id: tools
    @"{{repo}}" abandon "$1"

branches: tools
    @"{{repo}}" branches

[positional-arguments]
flow *knob: tools
    @"{{repo}}" flow "$@"
