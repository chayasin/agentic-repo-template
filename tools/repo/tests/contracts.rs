use std::fs;
use std::path::Path;
use std::process::Command;

const ITEM: &str = r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object",
  "required": ["name", "tags"],
  "additionalProperties": false,
  "properties": {
    "name": {"type": "string", "minLength": 1},
    "tags": {"type": "array", "items": {"$ref": "tag.json"}}
  }
}"#;

const TAG: &str = r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "string",
  "pattern": "^[a-z]+$"
}"#;

fn write(root: &Path, path: &str, text: &str) {
    let full = root.join(path);
    fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
    fs::write(full, text).expect("write");
}

fn repo(root: &Path) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_repo"))
        .arg("contracts")
        .current_dir(root)
        .output()
        .expect("run");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

fn tree() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    write(dir.path(), "contracts/schemas/item.json", ITEM);
    write(dir.path(), "contracts/schemas/tag.json", TAG);
    write(
        dir.path(),
        "contracts/fixtures/item.json",
        r#"{"name": "a", "tags": ["x"]}"#,
    );
    write(
        dir.path(),
        "contracts/fixtures/tag.plain.json",
        r#""plain""#,
    );
    dir
}

fn fails(dir: &Path, want: &str) {
    let (ok, text) = repo(dir);
    assert!(!ok && text.contains(want), "{want}\n{text}");
}

#[test]
fn no_contracts_folder_is_nothing_to_check() {
    let dir = tempfile::tempdir().expect("tempdir");
    let (ok, text) = repo(dir.path());
    assert!(ok && text.contains("nothing to check"), "{text}");
}

#[test]
fn a_contracts_folder_with_only_an_openapi_file_passes() {
    let dir = tempfile::tempdir().expect("tempdir");
    write(dir.path(), "contracts/openapi.yaml", "openapi: 3.1.0\n");
    let (ok, text) = repo(dir.path());
    assert!(ok && text.contains("nothing to check"), "{text}");
}

#[test]
fn an_invalid_fixture_must_fail_its_schema() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/fixtures/item.invalid.no-name.json",
        r#"{"tags": []}"#,
    );
    write(dir.path(), "contracts/fixtures/tag.invalid.json", r#"42"#);
    let (ok, text) = repo(dir.path());
    assert!(ok && text.contains("4 fixtures: ok"), "{text}");
}

#[test]
fn an_invalid_fixture_that_passes_fails() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/fixtures/item.invalid.json",
        r#"{"name": "a", "tags": []}"#,
    );
    fails(
        dir.path(),
        "item.invalid.json: marked invalid but item.json",
    );
}

#[test]
fn a_valid_looking_name_is_not_invalid() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/fixtures/item.invalidish.json",
        r#"{"tags": []}"#,
    );
    fails(dir.path(), "item.invalidish.json: item.json");
}

#[test]
fn schemas_in_subfolders_are_read() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/schemas/sub/leaf.json",
        r#"{"$ref": "../tag.json"}"#,
    );
    write(dir.path(), "contracts/fixtures/leaf.json", r#""ok""#);
    write(
        dir.path(),
        "contracts/fixtures/leaf.invalid.json",
        r#""NO""#,
    );
    let (ok, text) = repo(dir.path());
    assert!(ok && text.contains("3 schemas, 4 fixtures: ok"), "{text}");
    write(
        dir.path(),
        "contracts/schemas/sub/bad.json",
        r#"{"type": 3}"#,
    );
    fails(dir.path(), "schemas/sub/bad.json: not a valid schema");
}

#[test]
fn two_schemas_with_one_name_fail() {
    let dir = tree();
    write(dir.path(), "contracts/schemas/sub/tag.json", TAG);
    fails(
        dir.path(),
        "schemas/tag.json: same name as contracts/schemas/sub/tag.json",
    );
}

#[test]
fn a_good_tree_passes() {
    let dir = tree();
    let (ok, text) = repo(dir.path());
    assert!(ok && text.contains("2 schemas, 2 fixtures: ok"), "{text}");
}

#[test]
fn a_fixture_with_an_extra_field_fails() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/fixtures/item.json",
        r#"{"name": "a", "tags": [], "extra": 1}"#,
    );
    fails(dir.path(), "fixtures/item.json: item.json");
}

#[test]
fn a_fixture_fails_through_a_referenced_schema() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/fixtures/item.json",
        r#"{"name": "a", "tags": ["NO"]}"#,
    );
    fails(dir.path(), "fixtures/item.json");
}

#[test]
fn the_longest_schema_name_picks_the_schema() {
    let dir = tree();
    write(dir.path(), "contracts/schemas/item.strict.json", TAG);
    write(
        dir.path(),
        "contracts/fixtures/item.strict.one.json",
        r#""ab""#,
    );
    let (ok, text) = repo(dir.path());
    assert!(ok, "{text}");
}

#[test]
fn a_fixture_with_no_schema_fails() {
    let dir = tree();
    write(dir.path(), "contracts/fixtures/other.json", "{}");
    fails(dir.path(), "other.json: no schema to check it against");
}

#[test]
fn an_invalid_schema_fails() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/schemas/tag.json",
        r#"{"type": "no-such-type"}"#,
    );
    fails(dir.path(), "schemas/tag.json: not a valid schema");
}

#[test]
fn a_schema_no_fixture_reaches_fails() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/schemas/orphan.json",
        r#"{"type": "object"}"#,
    );
    fails(
        dir.path(),
        "schemas/orphan.json: no fixture uses this schema",
    );
}

#[test]
fn schemas_naming_each_other_without_a_fixture_fail() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/schemas/a.json",
        r##"{"$ref": "b.json#/$defs/x"}"##,
    );
    write(
        dir.path(),
        "contracts/schemas/b.json",
        r##"{"$defs": {"x": {"$ref": "a.json"}}}"##,
    );
    fails(dir.path(), "schemas/a.json: no fixture uses");
    fails(dir.path(), "schemas/b.json: no fixture uses");
}

#[test]
fn a_name_in_a_description_does_not_reach() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/schemas/note.json",
        r#"{"description": "see item.json"}"#,
    );
    fails(dir.path(), "schemas/note.json: no fixture uses");
}

#[test]
fn a_ref_inside_an_example_does_not_reach() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/schemas/lone.json",
        r#"{"type": "object"}"#,
    );
    write(
        dir.path(),
        "contracts/schemas/item.json",
        &ITEM.replace(
            r#""type": "object","#,
            r#""type": "object", "examples": [{"$ref": "lone.json"}],"#,
        ),
    );
    fails(dir.path(), "schemas/lone.json: no fixture uses");
}

#[test]
fn a_property_named_like_a_data_keyword_still_reaches() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/schemas/lone.json",
        r#"{"type": "object"}"#,
    );
    write(
        dir.path(),
        "contracts/schemas/item.json",
        &ITEM.replace(
            r#""properties": {"#,
            r#""properties": {"default": {"$ref": "lone.json"}, "enum": {"$ref": "lone.json"},"#,
        ),
    );
    let (ok, text) = repo(dir.path());
    assert!(ok, "{text}");
}

#[test]
fn a_schema_reached_only_by_id_and_fragment_passes() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/schemas/item.json",
        &ITEM.replace(
            r#""type": "object","#,
            r#""type": "object", "$defs": {"d": {"$ref": "https://example.test/shared#/$defs/n"}},"#,
        ),
    );
    write(
        dir.path(),
        "contracts/schemas/shared.json",
        r##"{"$id": "https://example.test/shared", "$defs": {"n": {"type": "string"}}}"##,
    );
    let (ok, text) = repo(dir.path());
    assert!(ok, "{text}");
}

#[test]
fn broken_json_is_named() {
    let dir = tree();
    write(dir.path(), "contracts/fixtures/item.json", "{");
    fails(dir.path(), "item.json: not readable JSON");
}

#[test]
fn a_missing_folder_fails_once_the_other_exists() {
    for folder in ["contracts/schemas", "contracts/fixtures"] {
        let dir = tree();
        fs::remove_dir_all(dir.path().join(folder)).expect("remove");
        fails(dir.path(), &format!("{folder}: folder is missing"));
    }
}
