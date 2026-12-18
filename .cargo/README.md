# .cargo — build settings for every Rust build here

Cargo finds this folder from the repo root, `tools/repo/` and any crate under it, so one place serves all.

| File | Holds |
|---|---|
| [config.toml](config.toml) | The gate as rustc wrapper, its three settings, and line-table debug info for dev and test builds |
| [rustc-gate.sh](rustc-gate.sh) | The machine-wide gate for every compile, from any worktree |

## The gate

A compile takes one of `REPO_RUSTC_SLOTS` slots and starts only when at least `REPO_RUSTC_FLOOR_MB` of
memory is free; below `REPO_RUSTC_CALM_MB`, a start waits two seconds more so each shows in memory
before the next. Probes (`-vV`, `--print`) pass straight through. Starts are admitted one at a time.

- **Never a hang.** After `REPO_RUSTC_WAIT_S` seconds of waiting (one line on stderr says when it starts; a short queue for admission stays silent)
  the compile runs anyway (default 600), with no slot or memory check, so a long queue that hits the cap
  all starts at once. The cap is a last resort against a stuck gate, not a throughput knob: raise it, do
  not lower it, on a slow or small machine. A setting that is not a whole number (slots and wait: positive), or a lock
  folder that is missing, unwritable or owned by someone else, runs the compile without the gate, with
  one line on stderr.
- **Settings.** The four numbers are in the `[env]` table of [config.toml](config.toml), the one place;
  a variable already set in the shell wins. `REPO_RUSTC_DIR` (default `/tmp/repo-rustc-<uid>`) is where
  the slots live, so every worktree of one user shares them; set it only to move them.
- **Locks.** A lock is a symbolic link to the pid of its holder. The gate script becomes the compiler by
  `exec`, so the pid, and the slot, last as long as the compile; a link whose pid is gone is taken over.
  Only `ln`, `readlink` and `kill`, so the same script runs on Linux and macOS.
- **Free memory.** Linux: `MemAvailable` from `/proc/meminfo`. macOS: free, inactive and speculative
  pages from `vm_stat`. Neither readable: the slots still hold, the floor is skipped.
- **macOS.** `/bin/sh` drops `DYLD_*` variables (SIP), which cargo sets for rustc; without them
  `rust-objcopy` cannot find `libLLVM`. The gate sets `DYLD_FALLBACK_LIBRARY_PATH` to the sysroot's `lib`.
- **Builds through `tools/repo/cargo.sh`** and plain `cargo` both reach it, since cargo reads this folder
  from the working directory upward; `RUSTC_WRAPPER` set in the shell replaces it.
- **Accepted edge cases.** Two compiles that find a dead admit lock at the same instant can both take it,
  so one extra compile runs. A pid reused by an unrelated long-lived process holds its slot until that
  process exits; waiters then run after the wait cap.
- **Wedged.** A killed compile frees its slot at once; if one is stuck, remove the link in the slot folder.
