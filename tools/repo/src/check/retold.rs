use super::{git, header};
use crate::settings::Settings;
use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;

static DATED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d{4}/\d{2}/(?:\d{2}/)?adr-(\d+-[a-z0-9-]+\.md)$").expect("re"));
static TOPIC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^topic: .*\n").expect("re"));
static REWRITTEN: [(LazyLock<Regex>, &str); 3] = [
    (
        LazyLock::new(|| Regex::new(r"\]\((?:/?[^)\s:/<][^)\s:]*)?\)").expect("re")),
        "]()",
    ),
    (
        LazyLock::new(|| {
            Regex::new(r"docs/adr/(?:template/|\d{4}/\d{2}/(?:\d{2}/)?)").expect("re")
        }),
        "docs/adr/",
    ),
    (
        LazyLock::new(|| Regex::new(r"\b(?:tadr-|ADR-0*)([1-9]\d*)").expect("re")),
        "adr-${1}",
    ),
];

fn words(text: &str) -> String {
    let (head, body) = header::split(text);
    let bare = format!("{}{body}", TOPIC.replace(head, ""));
    REWRITTEN.iter().fold(bare, |t, (found, with)| {
        found.replace_all(&t, *with).into_owned()
    })
}

fn target(folder: &str, from: &str) -> Option<String> {
    let rest = from.strip_prefix(&format!("{folder}/"))?;
    let kept = DATED.captures(rest)?;
    Some(format!("{folder}/template/tadr-{}", &kept[1]))
}

pub fn to_template(base: &str, from: &str, added: &[String]) -> bool {
    let root = Path::new(".");
    let Ok(settings) = Settings::read(root) else {
        return false;
    };
    let folder = settings.places.adrs.trim_end_matches('/');
    let Some(to) = target(folder, from).filter(|to| added.contains(to)) else {
        return false;
    };
    let old = git::show(base, from).or_else(|| git::show("HEAD", from));
    let new = std::fs::read_to_string(root.join(&to)).ok();
    settings.adrs.is_template(root) && old.zip(new).is_some_and(|(o, n)| words(&o) == words(&n))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_id_the_links_the_topic_and_the_path_may_differ() {
        let old = "---\nid: \"ADR-0003\"\n---\n# adr-3 — X\nSee [adr-1](../11/adr-1-a.md) in docs/adr/2026/11/adr-1-a.md.\n";
        let new = "---\nid: \"tadr-3\"\ntopic: \"records\"\n---\n# tadr-3 — X\nSee [tadr-1](tadr-1-a.md) in docs/adr/template/tadr-1-a.md.\n";
        assert_eq!(words(old), words(new));
        assert_ne!(words(old), words(&new.replace("— X", "— Y")));
        assert_ne!(words(old), words(&new.replace("tadr-1", "tadr-2")));
        assert_ne!(words(old), words(&format!("{new}topic: reversed\n")));
    }

    #[test]
    fn a_link_may_move_inside_the_repo_and_an_outside_one_may_not_change() {
        let moved = words("[a](../11/adr-1-a.md) [b](#top) [c](/docs/x.md)\n");
        assert_eq!(moved, words("[a](tadr-1-a.md) [b](#end) [c](x.md)\n"));
        for (old, new) in [
            ("https://a.example/1", "https://b.example/1"),
            ("//a.example/1", "//b.example/1"),
            ("mailto:a@example", "mailto:b@example"),
            ("HTTP://a.example", "x.md"),
            ("<https://a.example/1>", "<https://b.example/1>"),
        ] {
            assert_ne!(
                words(&format!("see [a]({old})\n")),
                words(&format!("see [a]({new})\n")),
                "{old}"
            );
        }
    }

    #[test]
    fn only_a_dated_adr_has_a_place_in_the_template_and_it_keeps_its_number_and_name() {
        let to = target("docs/adr", "docs/adr/2026/11/adr-3-x.md");
        assert_eq!(to.as_deref(), Some("docs/adr/template/tadr-3-x.md"));
        assert_eq!(target("docs/adr", "docs/adr/adr-3-x.md"), None);
        assert_eq!(target("docs/adr", "docs/adr/template/tadr-3-x.md"), None);
    }
}
