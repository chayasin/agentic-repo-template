const ALIASES: [(&str, &str); 4] = [
    ("builder", "code"),
    ("reviewer", "code review"),
    ("researcher", "research"),
    ("extractor", "extraction"),
];

pub fn role(name: &str) -> String {
    let want = name.replace('-', " ").to_lowercase();
    ALIASES
        .iter()
        .find(|(agent, _)| *agent == want)
        .map_or(want, |(_, role)| (*role).to_owned())
}
