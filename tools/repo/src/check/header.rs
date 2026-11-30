use regex::Regex;
use std::sync::OnceLock;

fn block() -> &'static Regex {
    static BLOCK: OnceLock<Regex> = OnceLock::new();
    BLOCK.get_or_init(|| Regex::new(r"(?s)\A---\n.*?\n---\n").expect("pattern"))
}

fn link() -> &'static Regex {
    static LINK: OnceLock<Regex> = OnceLock::new();
    LINK.get_or_init(|| Regex::new(r"\]\([^)\s]*\)").expect("pattern"))
}

pub fn split(text: &str) -> (&str, &str) {
    block()
        .find(text)
        .map_or(("", text), |m| text.split_at(m.end()))
}

pub fn body(text: &str) -> &str {
    split(text).1
}

pub fn without_links(text: &str) -> String {
    link().replace_all(split(text).0, "]()").into_owned()
}
