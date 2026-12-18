use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

fn folder(root: &Path, name: &str) -> std::path::PathBuf {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("manifest");
    let repo = root.join(name);
    fs::create_dir_all(repo.join("src")).expect("src");
    fs::create_dir_all(repo.join("tests")).expect("tests");
    for file in [
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "clippy.toml",
        "src/main.rs",
    ] {
        fs::write(repo.join(file), "x\n").expect("file");
        let ok = Command::new("touch")
            .args(["-t", "202001010000"])
            .arg(repo.join(file))
            .status()
            .expect("touch")
            .success();
        assert!(ok);
    }
    fs::write(repo.join("stamp"), "x\n").expect("stamp");
    let ok = Command::new("touch")
        .args(["-t", "202001010001"])
        .arg(repo.join("stamp"))
        .status()
        .expect("touch")
        .success();
    assert!(ok);
    fs::copy(Path::new(&manifest).join("cargo.sh"), repo.join("cargo.sh")).expect("cargo.sh");
    repo
}

fn run(repo: &Path, bin: &Path, target: &Path) {
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").expect("path"));
    let status = Command::new("sh")
        .arg(repo.join("cargo.sh"))
        .arg("build")
        .env("PATH", path)
        .env("CARGO_TARGET_DIR", target)
        .status()
        .expect("sh");
    assert!(status.success());
}

#[test]
fn a_new_folder_with_the_same_sources_rebuilds() {
    let dir = tempfile::tempdir().expect("tempdir");
    let bin = dir.path().join("bin");
    fs::create_dir_all(&bin).expect("bin");
    let fake = bin.join("cargo");
    fs::write(
        &fake,
        "#!/bin/sh\nif [ -n \"$(find src/main.rs -newer stamp)\" ]; then echo new; else echo old; fi >> \"$CARGO_TARGET_DIR/stamps\"\ntouch -t 202001010000 src/main.rs\n",
    )
    .expect("fake");
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).expect("chmod");
    let target = dir.path().join("target");
    let first = folder(dir.path(), "one");
    let second = folder(dir.path(), "two");
    run(&first, &bin, &target);
    run(&first, &bin, &target);
    run(&second, &bin, &target);
    let stamps = fs::read_to_string(target.join("stamps")).expect("stamps");
    let seen: Vec<&str> = stamps.lines().collect();
    assert_eq!(seen, ["new", "old", "new"], "{stamps}");
}
