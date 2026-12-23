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

const CASES: &str = "case\tpath\tvalue\texpect\nno-name\tname\nbad-tag\ttags.0\t\"NO\"\nextra\t+extra\t1\nno-tags\ttags\t[]\taccepted\n";

fn tree() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    write(dir.path(), "contracts/item.json", ITEM);
    write(dir.path(), "contracts/tag.json", TAG);
    write(
        dir.path(),
        "contracts/item.example.json",
        r#"{"name": "a", "tags": ["x"]}"#,
    );
    write(dir.path(), "contracts/item.cases.tsv", CASES);
    dir
}

fn passes(dir: &Path, want: &str) {
    let (ok, text) = repo(dir);
    assert!(ok && text.contains(want), "{want}\n{text}");
}

fn fails(dir: &Path, want: &str) {
    let (ok, text) = repo(dir);
    assert!(!ok && text.contains(want), "{want}\n{text}");
}

#[test]
fn no_contracts_or_only_an_openapi_file_is_nothing_to_check() {
    let dir = tempfile::tempdir().expect("tempdir");
    passes(dir.path(), "nothing to check");
    write(dir.path(), "contracts/openapi.yaml", "openapi: 3.1.0\n");
    passes(dir.path(), "nothing to check");
}

#[test]
fn a_good_tree_passes_its_cases() {
    let dir = tree();
    passes(dir.path(), "contracts: 2 schemas, 1 examples, 4 cases: ok");
}

#[test]
fn a_refused_case_the_schema_accepts_fails() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/item.cases.tsv",
        &format!("{CASES}fine\tname\t\"b\"\n"),
    );
    fails(
        dir.path(),
        "item.cases.tsv: case fine (line 6): item.json accepts it",
    );
}

#[test]
fn an_accepted_case_the_schema_refuses_fails() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/item.cases.tsv",
        &format!("{CASES}bad\tname\t\"\"\taccepted\n"),
    );
    fails(dir.path(), "case bad (line 6): item.json refuses it");
}

#[test]
fn rows_of_one_case_apply_together_and_the_root_can_be_replaced() {
    let dir = tree();
    let rows = "case\tpath\tvalue\nboth\tname\nboth\ttags.+1\t\"y\"\nwhole\t\t42\n";
    write(dir.path(), "contracts/item.cases.tsv", rows);
    passes(dir.path(), "1 examples, 2 cases: ok");
}

#[test]
fn a_bad_cases_file_is_named() {
    for (rows, want) in [
        (
            "name\tpath\tvalue\n",
            "line 1: the header is case, path, value, expect",
        ),
        (
            "case\tpath\tvalue\nx\tname\tnot json\n",
            "line 2: value not JSON",
        ),
        (
            "case\tpath\tvalue\nx\tname\t1\tmaybe\n",
            "line 2: expect is accepted or refused, not maybe",
        ),
        (
            "case\tpath\tvalue\nx\tnope.deeper\t1\n",
            "case x (line 2): no place \"nope.deeper\"",
        ),
        (
            "case\tpath\tvalue\nx\ttags.+5\t\"a\"\n",
            "no place \"tags.+5\"",
        ),
        ("case\tpath\tvalue\nx\t\n", "no place \"\""),
    ] {
        let dir = tree();
        write(dir.path(), "contracts/item.cases.tsv", rows);
        fails(dir.path(), want);
    }
}

#[test]
fn a_key_missing_from_the_example_fails_unless_marked_as_added() {
    for (rows, want) in [
        (
            "case\tpath\tvalue\nx\tnmae\t\"b\"\n",
            "case x (line 2): no \"nmae\" in the example at \"nmae\"; a key the case adds is marked +nmae",
        ),
        (
            "case\tpath\tvalue\nx\ttags.1\t\"y\"\n",
            "no \"1\" in the example at \"tags.1\"",
        ),
        ("case\tpath\tvalue\nx\tnmae\n", "no \"nmae\" in the example"),
        (
            "case\tpath\tvalue\nx\t+extra\n",
            "\"+extra\" adds, so it needs a value",
        ),
    ] {
        let dir = tree();
        write(dir.path(), "contracts/item.cases.tsv", rows);
        fails(dir.path(), want);
    }
}

#[test]
fn a_key_marked_as_added_that_the_example_has_fails() {
    for (rows, want) in [
        (
            "case\tpath\tvalue\nx\t+name\t1\n",
            "case x (line 2): \"name\" is already in the example; drop the + from \"+name\"",
        ),
        (
            "case\tpath\tvalue\nx\ttags.+0\t1\n",
            "\"0\" is already in the example; drop the + from \"tags.+0\"",
        ),
    ] {
        let dir = tree();
        write(dir.path(), "contracts/item.cases.tsv", rows);
        fails(dir.path(), want);
    }
}

#[test]
fn cases_without_an_example_fail() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/tag.cases.tsv",
        "case\tpath\tvalue\nn\t\t1\n",
    );
    fails(dir.path(), "tag.cases.tsv: no example beside it");
}

#[test]
fn schemas_in_subfolders_are_read() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/sub/leaf.json",
        r#"{"$ref": "../tag.json"}"#,
    );
    write(dir.path(), "contracts/sub/leaf.example.json", r#""ok""#);
    passes(dir.path(), "3 schemas, 2 examples");
    write(dir.path(), "contracts/sub/bad.json", r#"{"type": 3}"#);
    fails(dir.path(), "contracts/sub/bad.json: not a valid schema");
}

#[test]
fn two_schemas_with_one_name_fail() {
    let dir = tree();
    write(dir.path(), "contracts/sub/tag.json", TAG);
    fails(dir.path(), "tag.json: same name as contracts/sub/tag.json");
}

#[test]
fn an_example_must_pass_its_schema_and_have_one() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/item.example.json",
        r#"{"name": "a", "tags": ["NO"]}"#,
    );
    fails(dir.path(), "contracts/item.example.json: item.json");
    write(dir.path(), "contracts/other.example.json", "{}");
    fails(dir.path(), "other.example.json: no schema beside it");
}

#[test]
fn an_invalid_schema_fails() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/tag.json",
        r#"{"type": "no-such-type"}"#,
    );
    fails(dir.path(), "contracts/tag.json: not a valid schema");
}

#[test]
fn a_schema_no_example_reaches_fails() {
    for (name, text) in [
        ("orphan", r#"{"type": "object"}"#),
        ("note", r#"{"description": "see item.json"}"#),
    ] {
        let dir = tree();
        write(dir.path(), &format!("contracts/{name}.json"), text);
        fails(
            dir.path(),
            &format!("contracts/{name}.json: no example uses this schema"),
        );
    }
}

#[test]
fn schemas_naming_each_other_without_an_example_fail() {
    let dir = tree();
    write(
        dir.path(),
        "contracts/a.json",
        r##"{"$ref": "b.json#/$defs/x"}"##,
    );
    write(
        dir.path(),
        "contracts/b.json",
        r##"{"$defs": {"x": {"$ref": "a.json"}}}"##,
    );
    fails(dir.path(), "contracts/a.json: no example uses");
    fails(dir.path(), "contracts/b.json: no example uses");
}

#[test]
fn a_ref_inside_an_example_keyword_does_not_reach() {
    let dir = tree();
    write(dir.path(), "contracts/lone.json", r#"{"type": "object"}"#);
    let item = ITEM.replace(
        r#""type": "object","#,
        r#""type": "object", "examples": [{"$ref": "lone.json"}],"#,
    );
    write(dir.path(), "contracts/item.json", &item);
    fails(dir.path(), "contracts/lone.json: no example uses");
}

#[test]
fn a_property_named_like_a_data_keyword_still_reaches() {
    let dir = tree();
    write(dir.path(), "contracts/lone.json", r#"{"type": "object"}"#);
    let item = ITEM.replace(
        r#""properties": {"#,
        r#""properties": {"default": {"$ref": "lone.json"}, "enum": {"$ref": "lone.json"},"#,
    );
    write(dir.path(), "contracts/item.json", &item);
    passes(dir.path(), ": ok");
}

#[test]
fn a_schema_reached_only_by_id_and_fragment_passes() {
    let dir = tree();
    let item = ITEM.replace(
        r#""type": "object","#,
        r#""type": "object", "$defs": {"d": {"$ref": "https://example.test/shared#/$defs/n"}},"#,
    );
    write(dir.path(), "contracts/item.json", &item);
    write(
        dir.path(),
        "contracts/shared.json",
        r##"{"$id": "https://example.test/shared", "$defs": {"n": {"type": "string"}}}"##,
    );
    passes(dir.path(), ": ok");
}

#[test]
fn broken_json_and_the_old_layout_are_named() {
    let dir = tree();
    write(dir.path(), "contracts/item.example.json", "{");
    fails(dir.path(), "item.example.json: not readable JSON");
    let dir = tree();
    write(dir.path(), "contracts/fixtures/item.json", "{}");
    fails(dir.path(), "contracts/fixtures: the old layout");
}

const SETTINGS_SCHEMA: &str = r#"{
  "type": "object",
  "required": ["lengths"],
  "properties": {"lengths": {"type": "object", "properties": {"aim": {"type": "integer"}}}}
}"#;

const TOOL: &str = "tools/repo/contracts";

fn with_settings(yaml: &str) -> tempfile::TempDir {
    let dir = tree();
    write(
        dir.path(),
        &format!("{TOOL}/repo-settings.json"),
        SETTINGS_SCHEMA,
    );
    write(dir.path(), "docs/conventions/settings.yaml", yaml);
    dir
}

#[test]
fn the_tool_and_the_project_are_both_checked_and_the_tool_may_ship_schemas_only() {
    let dir = with_settings("lengths:\n  aim: 100\n");
    passes(
        dir.path(),
        "contracts: tools/repo/contracts: 1 schemas, 0 examples, 0 cases, docs/conventions/settings.yaml: ok",
    );
    passes(
        dir.path(),
        "contracts: contracts: 2 schemas, 1 examples, 4 cases: ok",
    );
    write(
        dir.path(),
        &format!("{TOOL}/repo-settings.cases.tsv"),
        "case\tpath\tvalue\nx\tlengths\n",
    );
    fails(dir.path(), "repo-settings.cases.tsv: no example beside it");
    write(
        dir.path(),
        &format!("{TOOL}/repo-settings.example.json"),
        r#"{"lengths": {"aim": 1}}"#,
    );
    passes(
        dir.path(),
        "tools/repo/contracts: 1 schemas, 1 examples, 1 cases",
    );
}

#[test]
fn the_settings_file_itself_is_checked_against_its_schema() {
    let dir = with_settings("lengths:\n  aim: many\n");
    fails(
        dir.path(),
        "docs/conventions/settings.yaml: repo-settings.json: \"many\" is not of type \"integer\" at /lengths/aim",
    );
    write(dir.path(), "docs/conventions/settings.yaml", "other: 1\n");
    fails(dir.path(), "\"lengths\" is a required property at (root)");
}

#[test]
fn unreadable_settings_are_named_absent_ones_skipped_and_a_missing_schema_fails() {
    let dir = with_settings("lengths: [\n");
    fails(
        dir.path(),
        "docs/conventions/settings.yaml: not readable YAML",
    );
    fs::remove_file(dir.path().join("docs/conventions/settings.yaml")).expect("remove");
    passes(dir.path(), "1 schemas, 0 examples, 0 cases: ok");
    write(
        dir.path(),
        "docs/conventions/settings.yaml",
        "lengths: {}\n",
    );
    write(dir.path(), &format!("{TOOL}/other.json"), "{}");
    fs::remove_file(dir.path().join(format!("{TOOL}/repo-settings.json"))).expect("remove");
    fails(
        dir.path(),
        "docs/conventions/settings.yaml: its schema repo-settings.json is missing",
    );
}
