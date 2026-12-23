use super::super::{git, header};
use super::Hit;
use super::rules::{Field, Gated, under};
use std::path::Path;

fn line_value(text: &str, field: &str) -> Option<String> {
    let head = header::split(text).0;
    head.lines().find_map(|line| {
        let rest = line.strip_prefix(field)?.strip_prefix(':')?;
        Some(rest.trim().trim_matches('"').trim_matches('\'').to_owned())
    })
}

fn holds(text: &str, field: &str, value: &str) -> bool {
    crate::read::header_field(text, field) == value
        || line_value(text, field).as_deref() == Some(value)
}

fn staged_text(path: &str) -> Option<String> {
    crate::branch::git::staged(Path::new("."), &["show", &format!(":{path}")]).ok()
}

fn sets(rule: &Field, path: &str) -> bool {
    let has = |text: String| holds(&text, &rule.field, &rule.value);
    if !staged_text(path).is_some_and(has) {
        return false;
    }
    let before = git::show("HEAD", path).or_else(|| moved_from(rule, path));
    !before.is_some_and(has)
}

fn moved_from(rule: &Field, path: &str) -> Option<String> {
    let args = [
        "diff",
        "--cached",
        "-M",
        "--name-status",
        "--diff-filter=R",
        "HEAD",
        "--",
    ];
    let listed =
        crate::branch::git::staged(Path::new("."), &[&args[..], &[&rule.path]].concat()).ok()?;
    let old = listed.lines().find_map(|line| {
        let mut parts = line.split('\t').skip(1);
        let (from, to) = (parts.next()?, parts.next()?);
        (to == path).then_some(from)
    })?;
    git::show("HEAD", old)
}

pub fn hits(gated: &Gated, paths: &[String]) -> Vec<Hit> {
    let mut found = Vec::new();
    for rule in &gated.fields {
        for path in paths.iter().filter(|p| under(p, &rule.path)) {
            if sets(rule, path) {
                let what = format!(
                    "{} set to {} under an owner-gated place (ownerGated.fields)",
                    rule.field, rule.value
                );
                found.push((path.clone(), what));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_header_field_is_read_bare_or_quoted_and_not_from_the_body() {
        let text = "---\nid: \"adr-1\"\nstatus: \"accepted\"\n---\nstatus: proposed\n";
        assert!(holds(text, "status", "accepted"));
        assert!(!holds(text, "status", "proposed"));
        assert!(holds("---\nstatus: proposed\n---\n", "status", "proposed"));
        assert!(!holds(text, "statusNote", "accepted"));
    }

    #[test]
    fn every_yaml_spelling_of_a_value_is_read_and_a_broken_header_by_its_line() {
        for line in [
            "status: accepted # ok",
            "\"status\": accepted",
            "status:\n  accepted",
            "status: !!str accepted",
            "status: \"\\x61ccepted\"",
            "? status\n: accepted",
            "status: accepted\nid: [",
        ] {
            let text = format!("---\n{line}\n---\nbody\n");
            assert!(holds(&text, "status", "accepted"), "{line}");
        }
    }
}
