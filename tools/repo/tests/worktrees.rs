use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn run(dir: &Path, program: &str, args: &[&str]) -> String {
    let out = Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .expect(program);
    assert!(
        out.status.success(),
        "{program} {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn git(dir: &Path, args: &[&str]) -> String {
    let mut all = vec!["-c", "user.name=t", "-c", "user.email=t@t"];
    all.extend_from_slice(args);
    run(dir, "git", &all)
}

fn copy_tracked(from: &Path, to: &Path) {
    let listing = git(
        from,
        &[
            "ls-files",
            "--",
            "tools/repo",
            "docs/conventions/settings.yaml",
        ],
    );
    for name in listing.lines() {
        let source = from.join(name);
        if !source.is_file() {
            continue;
        }
        let target = to.join(name);
        fs::create_dir_all(target.parent().expect("parent")).expect("mkdir");
        fs::copy(&source, &target).expect("copy");
    }
}

fn shared_target(fallback: &Path) -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| fallback.join("target"), PathBuf::from)
}

fn test_binary(clone: &Path, target: &Path) -> PathBuf {
    let out = Command::new("cargo")
        .args([
            "test",
            "--release",
            "--quiet",
            "--test",
            "guard",
            "--no-run",
        ])
        .args(["--message-format=json"])
        .current_dir(clone.join("tools/repo"))
        .env("CARGO_TARGET_DIR", target)
        .output()
        .expect("cargo");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.contains("\"executable\":\"") && l.contains("\"name\":\"guard\""))
        .filter_map(|l| l.split("\"executable\":\"").nth(1))
        .filter_map(|l| l.split('"').next())
        .map(PathBuf::from)
        .next_back()
        .expect("executable")
}

#[test]
#[ignore]
fn a_test_built_in_one_worktree_reads_the_settings_of_the_one_running_it() {
    let source = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("manifest"))
        .join("../..")
        .canonicalize()
        .expect("root");
    let dir = tempfile::tempdir().expect("tempdir");
    let clone = dir.path().join("clone");
    let other = dir.path().join("other");
    fs::create_dir_all(&clone).expect("clone");
    git(&clone, &["init", "-q", "-b", "main"]);
    copy_tracked(&source, &clone);
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "first"]);
    git(
        &clone,
        &[
            "worktree",
            "add",
            "-q",
            other.to_str().expect("path"),
            "-b",
            "other",
        ],
    );
    let binary = test_binary(&clone, &shared_target(dir.path()));
    fs::remove_file(clone.join("docs/conventions/settings.yaml")).expect("remove");
    let out = Command::new(&binary)
        .current_dir(other.join("tools/repo"))
        .env("CARGO_MANIFEST_DIR", other.join("tools/repo"))
        .output()
        .expect("run");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}
