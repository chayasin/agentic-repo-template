use crate::branch::Ctx;
use regex::Regex;
use std::path::{Component, Path};

fn pieces(result: &str) -> Vec<String> {
    let Some((_, tail)) = result.rsplit_once(';') else {
        return Vec::new();
    };
    let cited = Regex::new(r"\s*\([0-9a-f]{7,}[^)]*\)").expect("pattern");
    let link = Regex::new(r"^\[[^\]]*\]\(([^)]*)\)$").expect("pattern");
    let tail = cited.replace_all(tail, "");
    let mut found: Vec<String> = Vec::new();
    for token in tail.split(',') {
        let trimmed = token.trim();
        let inner = link
            .captures(trimmed)
            .map_or(trimmed, |c| c.get(1).map_or("", |m| m.as_str()));
        let word = inner.trim().trim_matches('`').to_owned();
        if !word.is_empty() && !found.contains(&word) {
            found.push(word);
        }
    }
    found
}

fn outside(word: &str) -> bool {
    let path = Path::new(word);
    path.is_absolute() || path.components().any(|c| matches!(c, Component::ParentDir))
}

pub(super) fn recorded_paths(ctx: &Ctx, result: &str) -> (Vec<String>, Vec<String>) {
    let (mut there, mut dropped) = (Vec::new(), Vec::new());
    for word in pieces(result) {
        if outside(&word) {
            dropped.push(format!("{word} (outside the repo)"));
        } else if word.contains(' ') {
            if word.contains('/') {
                dropped.push(format!("{word} (not a single path)"));
            }
        } else if ctx.root.join(&word).exists() {
            there.push(word);
        } else if word.contains('/') {
            dropped.push(format!(
                "{word} (missing on {})",
                ctx.settings.branches.main
            ));
        }
    }
    (there, dropped)
}
