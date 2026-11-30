use super::shared::{problem, starts_with_any};
use crate::check::{Problem, Repo};
use crate::markdown::code_lines;
use regex::Regex;
use std::sync::LazyLock;

static QUOTED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""[^"]*"|“[^”]*”|`[^`]*`"#).expect("re"));

pub fn check(repo: &Repo) -> Vec<Problem> {
    let retired = &repo.settings.structure.retired_words;
    let mut found = Vec::new();
    if retired.words.is_empty() {
        return found;
    }
    for (path, text) in repo.texts().iter() {
        if starts_with_any(path, &retired.exempt_paths) {
            continue;
        }
        let lines: Vec<&str> = text.split('\n').collect();
        let code = code_lines(&lines);
        for (index, raw) in lines.iter().enumerate().skip(8).filter(|(i, _)| !code[*i]) {
            let plain = QUOTED.replace_all(raw, "").to_lowercase();
            for w in retired
                .words
                .iter()
                .filter(|w| plain.contains(&w.word.to_lowercase()))
            {
                let message = format!("\"{}\" was retired by {}; say \"{}\"", w.word, w.by, w.say);
                found.push(problem(path, index as i64 + 1, "S-13", message));
            }
        }
    }
    found
}
