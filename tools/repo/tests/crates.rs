mod common;

use common::{repo, tree, write};
use std::fs;
use std::path::Path;

const ALLOWED: &str =
    "allowed: { crates/core: [], crates/store: [crates/core], crates/portal: [crates/store] }";

fn named(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.into()
    } else {
        format!("{prefix}-{name}")
    }
}

fn manifest(prefix: &str, name: &str, dependencies: &str) -> String {
    let package = named(prefix, name);
    format!("[package]\nname = \"{package}\"\nversion = \"0.1.0\"\n\n{dependencies}")
}

fn configured(prefix: &str) -> tempfile::TempDir {
    let dir = tree();
    let path = dir.path().join("docs/conventions/settings.yaml");
    let text = fs::read_to_string(&path).expect("settings");
    let text = text.replace("  allowed: {}", &format!("  {ALLOWED}"));
    let text = text.replace("cratePrefix: \"\"", &format!("cratePrefix: \"{prefix}\""));
    fs::write(&path, text).expect("write");
    for name in ["core", "store", "portal"] {
        write(
            dir.path(),
            &format!("crates/{name}/Cargo.toml"),
            &manifest(prefix, name, ""),
        );
    }
    dir
}

fn s12(root: &Path) -> String {
    repo(root, &["check"])
        .1
        .lines()
        .filter(|l| l.contains("S-12"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn fails(prefix: &str, dependencies: &str, want: &str) {
    let dir = configured(prefix);
    write(
        dir.path(),
        "crates/core/Cargo.toml",
        &manifest(prefix, "core", dependencies),
    );
    let text = s12(dir.path());
    assert!(text.contains(want), "{want}\n{text}");
}

fn both(check: fn(&str)) {
    check("");
    check("app");
}

#[test]
fn no_crates_folder_passes() {
    let dir = tree();
    assert_eq!(s12(dir.path()), "");
}

#[test]
fn crates_with_no_dependencies_pass() {
    both(|prefix| assert_eq!(s12(configured(prefix).path()), ""));
}

#[test]
fn an_allowed_arrow_passes_in_every_style() {
    both(|prefix| {
        let dir = configured(prefix);
        let core = named(prefix, "core");
        let text = format!(
            "[dependencies]\n{core} = {{ path = \"../core\" }}\n\n[dev-dependencies]\nc = {{ package = \"{core}\", path = \"../core\" }}\n"
        );
        write(
            dir.path(),
            "crates/store/Cargo.toml",
            &manifest(prefix, "store", &text),
        );
        assert_eq!(s12(dir.path()), "");
    });
}

#[test]
fn an_outside_dependency_is_not_an_import() {
    both(|prefix| {
        let dir = configured(prefix);
        let text =
            "[dependencies]\nserde = \"1\"\ntoml = { version = \"1\", default-features = false }\n";
        write(
            dir.path(),
            "crates/core/Cargo.toml",
            &manifest(prefix, "core", text),
        );
        assert_eq!(s12(dir.path()), "");
    });
}

#[test]
fn a_forbidden_dependency_fails_with_its_line() {
    both(|prefix| {
        let store = named(prefix, "store");
        fails(
            prefix,
            &format!("[dependencies]\n{store} = {{ path = \"../store\" }}\n"),
            "crates/core/Cargo.toml:6  S-12  crates/core may not import crates/store",
        );
    });
}

#[test]
fn a_dotted_table_fails() {
    both(|prefix| {
        let portal = named(prefix, "portal");
        fails(
            prefix,
            &format!("[dev-dependencies.{portal}]\npath = \"../portal\"\n"),
            "crates/core may not import crates/portal",
        );
    });
}

#[test]
fn a_quoted_key_fails() {
    both(|prefix| {
        let portal = named(prefix, "portal");
        fails(
            prefix,
            &format!("[dependencies]\n\"{portal}\" = {{ path = \"../portal\" }}\n"),
            "crates/core may not import crates/portal",
        );
    });
}

#[test]
fn a_rename_is_decided_by_the_package_name() {
    both(|prefix| {
        let store = named(prefix, "store");
        fails(
            prefix,
            &format!(
                "[dependencies]\nrenamed = {{ package = \"{store}\", path = \"../store\" }}\n"
            ),
            "crates/core may not import crates/store",
        );
    });
}

#[test]
fn a_target_specific_and_a_build_dependency_fail() {
    both(|prefix| {
        let store = named(prefix, "store");
        let portal = named(prefix, "portal");
        let text = format!(
            "[target.'cfg(unix)'.dependencies]\n{store} = {{ path = \"../store\" }}\n\n[build-dependencies]\n{portal} = {{ path = \"../portal\" }}\n"
        );
        fails(prefix, &text, "crates/core may not import crates/store");
        fails(prefix, &text, "crates/core may not import crates/portal");
    });
}

#[test]
fn a_crate_with_no_row_fails_and_so_does_a_dependency_on_one() {
    both(|prefix| {
        let dir = configured(prefix);
        write(
            dir.path(),
            "crates/ghost/Cargo.toml",
            &manifest(prefix, "ghost", ""),
        );
        let text = s12(dir.path());
        assert!(
            text.contains(
                "crates/ghost/Cargo.toml:1  S-12  crates/ghost has no row in imports.allowed"
            ),
            "{text}"
        );
        let ghost = named(prefix, "ghost");
        let text = format!("[dependencies]\n{ghost} = {{ path = \"../ghost\" }}\n");
        write(
            dir.path(),
            "crates/core/Cargo.toml",
            &manifest(prefix, "core", &text),
        );
        let text = s12(dir.path());
        assert!(
            text.contains("crates/core may not import crates/ghost"),
            "{text}"
        );
    });
}

#[test]
fn a_prefix_less_name_with_no_crate_folder_is_outside() {
    let dir = configured("");
    let text = "[dependencies]\nghost = \"1\"\n";
    write(
        dir.path(),
        "crates/core/Cargo.toml",
        &manifest("", "core", text),
    );
    assert_eq!(s12(dir.path()), "");
}

#[test]
fn a_manifest_that_is_not_toml_fails() {
    let dir = configured("");
    write(dir.path(), "crates/core/Cargo.toml", "[package\nname = \n");
    let text = s12(dir.path());
    assert!(
        text.contains("crates/core/Cargo.toml:1  S-12  crates/core/Cargo.toml is not valid TOML"),
        "{text}"
    );
}

#[test]
fn a_string_that_names_a_crate_is_not_an_import() {
    both(|prefix| {
        let dir = configured(prefix);
        write(
            dir.path(),
            "crates/core/src/lib.rs",
            "pub const A: &str = \"use store::x;\";\n",
        );
        assert_eq!(s12(dir.path()), "");
    });
}

#[test]
fn a_workspace_dependency_takes_its_package_name_from_the_workspace_entry() {
    both(|prefix| {
        let dir = configured(prefix);
        let store = named(prefix, "store");
        write(
            dir.path(),
            "crates/Cargo.toml",
            &format!(
                "[workspace]\nmembers = [\"core\"]\n\n[workspace.dependencies]\nshared = {{ package = \"{store}\", path = \"store\" }}\nserde = \"1\"\n"
            ),
        );
        let text = "[dependencies]\nshared = { workspace = true }\nserde = { workspace = true }\n";
        write(
            dir.path(),
            "crates/core/Cargo.toml",
            &manifest(prefix, "core", text),
        );
        let text = s12(dir.path());
        assert!(
            text.contains(
                "crates/core/Cargo.toml:6  S-12  crates/core may not import crates/store"
            ),
            "{text}"
        );
        assert_eq!(text.lines().count(), 1, "{text}");
    });
}
