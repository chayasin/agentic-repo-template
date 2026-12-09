use crate::support::*;
use std::fs;

#[test]
fn a_300_character_title_makes_a_file_name_cut_at_a_word_and_keeps_the_full_title() {
    let dir = records();
    let root = dir.path();
    let title = "extraordinarily lengthy ".repeat(13);
    let title = title.trim();
    assert!(title.len() > 290);
    let said = run(root, &["request"], Some("long\n"));
    let request = written(&text(&said.stdout));
    let day = request.rsplit('/').next().expect("n")[..10].replace('-', "");
    let made = [
        ok(root, &["want", title, &format!("R-{day}-1")]),
        ok(root, &["task", "M1", title]),
    ];
    let out = run(root, &["ask", title], Some(BODY));
    assert!(out.status.success(), "{}", text(&out.stderr));
    for wrote in made
        .iter()
        .map(|m| written(m))
        .chain([written(&text(&out.stdout))])
    {
        let name = wrote.rsplit('/').next().expect("name");
        assert!(name.len() <= 80, "{name}");
        assert!(name.contains("extraordinarily-lengthy"), "{name}");
        assert!(!name.contains("lengthy-.") && !name.contains("extraordinarily-lengthy-extraordinarily-lengthy-extraordinarily-lengthy-extraordinarily"), "{name}");
        let file = fs::read_to_string(root.join(&wrote)).expect("read");
        assert!(file.contains(title), "{file}");
    }
}

#[test]
fn a_settings_file_without_max_slug_still_works_and_a_tiny_one_is_refused() {
    let dir = records();
    let root = dir.path();
    let path = root.join("docs/conventions/settings.yaml");
    let settings = fs::read_to_string(&path).expect("settings");
    fs::write(&path, settings.replace("  maxSlug: 60\n", "")).expect("write");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "no maxSlug"]);
    ok(root, &["task", "M1", "Still works"]);
    let small = fs::read_to_string(&path).expect("settings");
    fs::write(
        &path,
        small.replace("pageLines: 150", "pageLines: 150\n  maxSlug: 0"),
    )
    .expect("write");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "tiny maxSlug"]);
    assert!(fails(root, &["task", "M1", "Refused"]).contains("maxSlug"));
}
