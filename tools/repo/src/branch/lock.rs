use super::git;
use std::fs::{File, OpenOptions, TryLockError};
use std::path::Path;
use std::time::{Duration, Instant};

const WAIT: Duration = Duration::from_secs(10);
const STEP: Duration = Duration::from_millis(50);

#[derive(Debug)]
pub struct Lock {
    _file: File,
}

const RECORDS: &str = "repo-records.flock";
const LANDING: &str = "repo-land.flock";

impl Lock {
    pub fn acquire(root: &Path) -> Result<Lock, String> {
        Lock::acquire_within(root, WAIT)
    }

    pub fn acquire_within(root: &Path, wait: Duration) -> Result<Lock, String> {
        Lock::named(
            root,
            RECORDS,
            wait,
            "another command has been writing records",
        )
    }

    pub fn lander(root: &Path, wait: Duration) -> Result<Lock, String> {
        let busy = "another land is running";
        if let Ok(lock) = Lock::named(root, LANDING, Duration::ZERO, busy) {
            return Ok(lock);
        }
        eprintln!("waiting for the land that is running; lands go one at a time");
        Lock::named(root, LANDING, wait, busy)
    }

    fn named(root: &Path, file: &str, wait: Duration, busy: &str) -> Result<Lock, String> {
        let common = git::run(root, &["rev-parse", "--git-common-dir"])?;
        let path = root.join(common).join(file);
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        let until = Instant::now() + wait;
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Lock { _file: file }),
                Err(TryLockError::Error(e)) => return Err(e.to_string()),
                Err(TryLockError::WouldBlock) if Instant::now() >= until => {
                    return Err(format!(
                        "{busy} for {} s ({}); try again",
                        wait.as_secs(),
                        path.display()
                    ));
                }
                Err(TryLockError::WouldBlock) => std::thread::sleep(STEP),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::process::{Child, ChildStdout, Command, Stdio};
    use std::sync::atomic::{AtomicUsize, Ordering};

    const SHORT: Duration = Duration::from_millis(100);

    fn repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("tempdir");
        git::run(dir.path(), &["init", "-q"]).expect("init");
        dir
    }

    fn holder(dir: &Path, seconds: u64) -> (Child, ChildStdout) {
        let mut child = Command::new(std::env::current_exe().expect("exe"))
            .args([
                "--exact",
                "branch::lock::tests::hold_for_the_parent",
                "--nocapture",
            ])
            .env("LOCK_REPO", dir)
            .env("LOCK_SECONDS", seconds.to_string())
            .stdout(Stdio::piped())
            .spawn()
            .expect("spawn");
        let out = child.stdout.take().expect("stdout");
        let mut reader = BufReader::new(out);
        let mut line = String::new();
        while line.trim_end() != "held" {
            line.clear();
            assert!(
                reader.read_line(&mut line).expect("read") > 0,
                "no held line"
            );
        }
        (child, reader.into_inner())
    }

    #[test]
    fn hold_for_the_parent() {
        let (Ok(dir), Ok(seconds)) = (std::env::var("LOCK_REPO"), std::env::var("LOCK_SECONDS"))
        else {
            return;
        };
        let _lock = Lock::acquire(Path::new(&dir)).expect("lock");
        println!("held");
        std::thread::sleep(Duration::from_secs(seconds.parse().expect("seconds")));
    }

    #[test]
    fn eight_racing_threads_never_hold_it_together() {
        let dir = repo();
        let active = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    let lock = Lock::acquire(dir.path()).expect("lock");
                    assert_eq!(active.fetch_add(1, Ordering::SeqCst), 0);
                    std::thread::sleep(Duration::from_millis(10));
                    active.fetch_sub(1, Ordering::SeqCst);
                    drop(lock);
                });
            }
        });
    }

    #[test]
    fn a_second_process_waits_while_the_first_holds_the_lock() {
        let dir = repo();
        let (mut child, _out) = holder(dir.path(), 1);
        let refused = Lock::acquire_within(dir.path(), SHORT);
        assert!(refused.expect_err("held").contains("another command"));
        let started = Instant::now();
        Lock::acquire(dir.path()).expect("after the holder exits");
        assert!(started.elapsed() > Duration::from_millis(300));
        child.wait().expect("wait");
    }

    #[test]
    fn a_killed_holders_lock_is_free_at_once() {
        let dir = repo();
        let (mut child, _out) = holder(dir.path(), 60);
        assert!(Lock::acquire_within(dir.path(), SHORT).is_err());
        child.kill().expect("kill");
        child.wait().expect("wait");
        Lock::acquire_within(dir.path(), SHORT).expect("free");
    }
}
