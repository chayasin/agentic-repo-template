#!/bin/sh
set -u

run() {
    if [ "$(uname -s)" = Darwin ]; then
        sysroot=$("$1" --print sysroot 2>/dev/null || true)
        if [ -n "$sysroot" ]; then
            DYLD_FALLBACK_LIBRARY_PATH="$sysroot/lib:${HOME:-/var/empty}/lib:/usr/local/lib:/usr/lib"
            export DYLD_FALLBACK_LIBRARY_PATH
        fi
    fi
    exec "$@"
}

case " $* " in
    *" -vV "*|*"--print"*) exec "$@" ;;
esac

number() {
    case "$2" in
        ""|*[!0-9]*|0?*) return 1 ;;
    esac
    [ "${#2}" -le 9 ] && [ "$2" -ge "$1" ]
}

slots=${REPO_RUSTC_SLOTS:-4}
floor_mb=${REPO_RUSTC_FLOOR_MB:-1536}
calm_mb=${REPO_RUSTC_CALM_MB:-3072}
wait_s=${REPO_RUSTC_WAIT_S:-600}
number 1 "$slots" || { echo "rustc-gate: REPO_RUSTC_SLOTS=$slots is not a positive integer; compiling without the gate" >&2; run "$@"; }
number 0 "$floor_mb" || { echo "rustc-gate: REPO_RUSTC_FLOOR_MB=$floor_mb is not a whole number; compiling without the gate" >&2; run "$@"; }
number 0 "$calm_mb" || { echo "rustc-gate: REPO_RUSTC_CALM_MB=$calm_mb is not a whole number; compiling without the gate" >&2; run "$@"; }
number 1 "$wait_s" || { echo "rustc-gate: REPO_RUSTC_WAIT_S=$wait_s is not a positive integer; compiling without the gate" >&2; run "$@"; }
floor=$((floor_mb * 1024))
calm=$((calm_mb * 1024))

dir=${REPO_RUSTC_DIR:-/tmp/repo-rustc-$(id -u)}
mkdir -p "$dir" 2>/dev/null
if [ ! -d "$dir" ] || [ ! -w "$dir" ] || [ ! -O "$dir" ]; then
    echo "rustc-gate: $dir is missing, not writable or not yours; compiling without the gate" >&2
    run "$@"
fi

free_kb() {
    if [ -r /proc/meminfo ]; then
        awk '/^MemAvailable:/ { print $2 }' /proc/meminfo
    elif command -v vm_stat >/dev/null 2>&1; then
        vm_stat | awk '
            /page size of/ { for (i = 1; i <= NF; i++) if ($i == "of") size = $(i + 1) }
            /^Pages (free|inactive|speculative):/ { gsub(/\./, "", $NF); pages += $NF }
            END { print int(pages * size / 1024) }'
    else
        echo 999999999
    fi
}

claim() {
    ln -s "$$" "$1" 2>/dev/null && return 0
    holder=$(readlink "$1" 2>/dev/null || true)
    if [ -n "$holder" ] && ! kill -0 "$holder" 2>/dev/null; then
        rm -f "$1"
        ln -s "$$" "$1" 2>/dev/null && return 0
    fi
    return 1
}

release() {
    [ "$(readlink "$1" 2>/dev/null || true)" = "$$" ] && rm -f "$1"
    return 0
}

release_all() {
    release "$dir/admit"
    i=0
    while [ "$i" -lt "$slots" ]; do
        release "$dir/slot$i"
        i=$((i + 1))
    done
}

take_slot() {
    i=0
    while [ "$i" -lt "$slots" ]; do
        claim "$dir/slot$i" && return 0
        i=$((i + 1))
    done
    return 1
}

waited=0
announced=0
notice=10
tick() {
    if [ "$announced" -eq 0 ] && [ "$waited" -ge "$notice" ]; then
        echo "rustc-gate: waiting for a slot or free memory, at most ${wait_s}s" >&2
        announced=1
    fi
    waited=$((waited + 1))
    if [ "$waited" -gt "$wait_s" ]; then
        echo "rustc-gate: waited ${wait_s}s; compiling anyway" >&2
        release "$dir/admit"
        trap - INT TERM HUP
        run "$@"
    fi
    sleep 1
}

trap 'release_all; exit 1' INT TERM HUP

until claim "$dir/admit"; do
    tick "$@"
done
notice=0
until take_slot; do
    tick "$@"
done
while [ "$(free_kb)" -lt "$floor" ]; do
    tick "$@"
done
if [ "$(free_kb)" -lt "$calm" ]; then
    sleep 2
fi
release "$dir/admit"
trap - INT TERM HUP
run "$@"
