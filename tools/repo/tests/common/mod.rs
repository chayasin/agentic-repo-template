use std::fs;
use std::path::Path;
use std::process::Command;

pub fn write(root: &Path, path: &str, text: &str) {
    let full = root.join(path);
    fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
    fs::write(full, text).expect("write");
}

#[allow(dead_code)]
pub fn repo(root: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_repo"))
        .args(args)
        .env_remove("REPO_COMMIT_INDEX")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .current_dir(root)
        .output()
        .expect("run");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

pub fn tree() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("manifest");
    let settings = fs::read_to_string(
        std::path::Path::new(&manifest).join("../../docs/conventions/settings.yaml"),
    )
    .expect("settings");
    write(dir.path(), "docs/conventions/settings.yaml", &settings);
    write(
        dir.path(),
        "docs/README.md",
        "# Docs\n\n- [conventions/](conventions/README.md)\n- [guide.md](guide.md)\n",
    );
    write(
        dir.path(),
        "docs/conventions/README.md",
        "# C\n\n- [settings.yaml](settings.yaml)\n",
    );
    write(
        dir.path(),
        "docs/guide.md",
        "# Guide\n*Status: draft.*\n## Search\nอยากให้ระบบค้นหาข้อความภาษาไทยได้ and the review agent.\n",
    );
    write(
        dir.path(),
        "AGENTS.md",
        "# A\n\n| Path | Holds |\n|---|---|\n| `docs/` | docs |\n| `records/` | records |\n| `tools/` | tools |\n\n## Rules\n\n1. **One.** x\n2. **Two.** y\n",
    );
    dir
}
