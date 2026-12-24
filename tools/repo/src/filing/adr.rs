use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;

pub const TEMPLATE: &str = "template";

static FLAT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d{4})-[a-z0-9-]+\.md$").expect("re"));
static DATED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\d{4}/\d{2}/(?:\d{2}/)?adr-([1-9]\d*)-[a-z0-9-]+\.md$").expect("re")
});
static OWN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^template/tadr-([1-9]\d*)-[a-z0-9-]+\.md$").expect("re"));
static NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:\d{4}|t?adr-\d+)-[a-z0-9-]+\.md$").expect("re"));
static SPLIT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:template/)?(?:past|topic)(?:-[a-z0-9-]+)?\.md$").expect("re")
});

pub fn number(rel: &str) -> Option<u64> {
    let found = [&FLAT, &DATED, &OWN]
        .into_iter()
        .find_map(|p| p.captures(rel))?;
    found[1].parse().ok()
}

pub fn is_flat(rel: &str) -> bool {
    FLAT.is_match(rel)
}

pub fn is_own(rel: &str) -> bool {
    OWN.is_match(rel)
}

pub fn is_split_page(rel: &str) -> bool {
    SPLIT.is_match(rel)
}

pub fn word(rel: &str) -> &'static str {
    if is_own(rel) { "tadr" } else { "adr" }
}

pub fn id_at(rel: &str) -> Option<String> {
    Some(id(word(rel), number(rel)?))
}

pub fn files(root: &Path, place: &str) -> Vec<String> {
    let mut found = super::files_where(root, place, &NAME);
    found.retain(|rel| number(rel).is_some());
    found
}

pub fn name(word: &str, n: u64, slug: &str) -> String {
    format!("{word}-{n}-{slug}.md")
}

pub fn id(word: &str, n: u64) -> String {
    format!("{word}-{n}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_projects_adr_is_dated_or_flat_by_its_old_number_and_the_templates_is_flat_in_its_folder() {
        assert_eq!(number("0015-records-by-date.md"), Some(15));
        assert_eq!(
            id_at("2026/12/adr-15-records-by-date.md").as_deref(),
            Some("adr-15")
        );
        assert_eq!(number("2026/12/19/adr-16-x.md"), Some(16));
        assert_eq!(id_at("template/tadr-3-x.md").as_deref(), Some("tadr-3"));
        for no in [
            "README.md",
            "2026/12/README.md",
            "2026/12/0015-x.md",
            "adr-15-x.md",
            "tadr-15-x.md",
            "template/adr-15-x.md",
            "2026/12/tadr-15-x.md",
            "2026/12/adr-032-x.md",
            "template/tadr-032-x.md",
            "template/tadr-0-x.md",
            "template/2026/tadr-1-x.md",
        ] {
            assert_eq!(number(no), None, "{no}");
        }
        assert!(is_flat("0003-x.md") && !is_flat("2026/11/adr-3-x.md"));
        assert!(is_split_page("past.md") && is_split_page("template/topic-records-2.md"));
        assert!(!is_split_page("2026/past.md"));
    }
}
