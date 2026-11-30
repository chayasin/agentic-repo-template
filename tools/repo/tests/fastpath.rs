use std::fs;
use std::path::Path;
use std::process::Command;

fn manifest() -> String {
    std::env::var("CARGO_MANIFEST_DIR").expect("manifest")
}

fn touch(path: &Path, stamp: &str) {
    let ok = Command::new("touch")
        .args(["-t", stamp])
        .arg(path)
        .status()
        .expect("touch")
        .success();
    assert!(ok, "touch {path:?}");
}

fn setup() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    fs::copy(
        Path::new(&manifest()).join("../../justfile"),
        root.join("justfile"),
    )
    .expect("justfile");
    let repo = root.join("tools/repo");
    fs::create_dir_all(repo.join("src")).expect("src");
    fs::create_dir_all(repo.join("tests")).expect("tests");
    fs::create_dir_all(repo.join("target/own")).expect("own");
    for name in [
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "clippy.toml",
    ] {
        fs::write(repo.join(name), "x\n").expect("file");
        touch(&repo.join(name), "202001010000");
    }
    fs::write(repo.join("src/main.rs"), "x\n").expect("src");
    touch(&repo.join("src/main.rs"), "202001010000");
    fs::write(
        repo.join("cargo.sh"),
        "#!/bin/sh\necho run >> \"$(dirname \"$0\")/calls\"\n",
    )
    .expect("cargo.sh");
    Command::new("chmod")
        .arg("+x")
        .arg(repo.join("cargo.sh"))
        .status()
        .expect("chmod");
    dir
}

fn calls(root: &Path) -> usize {
    fs::read_to_string(root.join("tools/repo/calls")).map_or(0, |s| s.lines().count())
}

fn tools_with(root: &Path, home: &Path) {
    let status = Command::new("just")
        .arg("tools")
        .current_dir(root)
        .env("HOME", home)
        .status()
        .expect("just");
    assert!(status.success());
}

fn tools(root: &Path) {
    let home = std::env::var("HOME").expect("home");
    tools_with(root, Path::new(&home));
}

fn own(root: &Path) -> std::path::PathBuf {
    root.join("tools/repo/target/own/repo")
}

fn install(root: &Path) {
    fs::write(own(root), "bin").expect("own");
    Command::new("chmod")
        .arg("+x")
        .arg(own(root))
        .status()
        .expect("chmod");
    touch(&own(root), "202101010000");
}

#[test]
fn builds_when_the_copy_is_missing() {
    let dir = setup();
    tools(dir.path());
    assert_eq!(calls(dir.path()), 1);
}

#[test]
fn skips_when_the_copy_is_newer_than_every_source() {
    let dir = setup();
    install(dir.path());
    tools(dir.path());
    assert_eq!(calls(dir.path()), 0);
}

#[test]
fn builds_when_a_source_is_newer_than_the_copy() {
    let dir = setup();
    install(dir.path());
    let src = dir.path().join("tools/repo/src/main.rs");
    touch(&src, "202201010000");
    tools(dir.path());
    assert_eq!(calls(dir.path()), 1);
}

#[test]
fn builds_when_a_test_file_is_newer_than_the_copy() {
    let dir = setup();
    install(dir.path());
    let file = dir.path().join("tools/repo/tests/a.rs");
    fs::write(&file, "x\n").expect("test");
    touch(&file, "202201010000");
    tools(dir.path());
    assert_eq!(calls(dir.path()), 1);
}

#[test]
fn builds_when_a_cargo_lock_is_newer_than_the_copy() {
    let dir = setup();
    install(dir.path());
    touch(&dir.path().join("tools/repo/Cargo.lock"), "202201010000");
    tools(dir.path());
    assert_eq!(calls(dir.path()), 1);
}

#[test]
fn builds_when_a_new_file_sits_in_a_new_folder() {
    let dir = setup();
    install(dir.path());
    let folder = dir.path().join("tools/repo/src/deep/er");
    fs::create_dir_all(&folder).expect("folder");
    fs::write(folder.join("new.rs"), "x\n").expect("new");
    touch(&folder.join("new.rs"), "202201010000");
    tools(dir.path());
    assert_eq!(calls(dir.path()), 1);
}

#[test]
fn builds_again_when_a_source_changed_during_the_build() {
    let dir = setup();
    let root = dir.path();
    fs::copy(
        Path::new(&manifest()).join("cargo.sh"),
        root.join("tools/repo/cargo.sh"),
    )
    .expect("cargo.sh");
    let bin = root.join(".cargo/bin");
    fs::create_dir_all(&bin).expect("bin");
    let fake = "#!/bin/sh\nsleep 1\necho edit >> src/main.rs\nmkdir -p \"$CARGO_TARGET_DIR/release\"\necho bin > \"$CARGO_TARGET_DIR/release/repo\"\nchmod +x \"$CARGO_TARGET_DIR/release/repo\"\necho run >> \"$PWD/calls\"\n";
    fs::write(bin.join("cargo"), fake).expect("cargo");
    Command::new("chmod")
        .arg("+x")
        .arg(bin.join("cargo"))
        .status()
        .expect("chmod");
    tools_with(root, root);
    tools_with(root, root);
    assert_eq!(calls(root), 2);
}
