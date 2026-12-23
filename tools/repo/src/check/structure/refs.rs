use super::shared::{bare, name_of, parent, problem, starts_with_any};
use crate::build::resolve;
use crate::check::{Problem, Repo};
use crate::markdown::{LINK, code_lines};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

pub struct Use {
    pub line: usize,
    pub text: String,
    pub target: String,
}

static CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`]*`").expect("re"));
static RULE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\brule (\d+)\b").expect("re"));
static SECTION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"§(\d+)").expect("re"));
static RULE_ITEM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^(\d+)\. ").expect("re"));
static HEADING_ITEM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^#{2,} (\d+)\.").expect("re"));

pub fn uses(path: &str, text: &str) -> Vec<Use> {
    let lines: Vec<&str> = text.split('\n').collect();
    let code = code_lines(&lines);
    let mut found = Vec::new();
    for (index, raw) in lines.iter().enumerate().filter(|(i, _)| !code[*i]) {
        let clean = CODE.replace_all(raw, "");
        for m in LINK.captures_iter(&clean) {
            let target = m[2].split('#').next().unwrap_or("");
            if target.is_empty() {
                continue;
            }
            if ["http:", "https:", "mailto:"]
                .iter()
                .any(|p| target.starts_with(p))
            {
                continue;
            }
            found.push(Use {
                line: index + 1,
                text: m[1].to_string(),
                target: resolve(path, target),
            });
        }
    }
    found
}

fn numbers(text: &str, rules: bool) -> HashSet<String> {
    let (pattern, body) = if rules {
        (&*RULE_ITEM, text.split("## Rules").nth(1).unwrap_or(""))
    } else {
        (&*HEADING_ITEM, text)
    };
    pattern
        .captures_iter(body)
        .map(|c| c[1].to_string())
        .collect()
}

struct Targets<'a> {
    repo: &'a Repo<'a>,
    cache: HashMap<(String, bool), HashSet<String>>,
}

impl Targets<'_> {
    fn text(&self, path: &str) -> String {
        let loaded = self.repo.texts().get(path).map(str::to_string);
        let read = || std::fs::read_to_string(self.repo.root.join(path)).ok();
        loaded.or_else(read).unwrap_or_default()
    }

    fn numbered(&mut self, target: &str, rules: bool) -> &HashSet<String> {
        if !self.cache.contains_key(&(target.to_string(), rules)) {
            let found = self.compute(target, rules);
            self.cache.insert((target.to_string(), rules), found);
        }
        &self.cache[&(target.to_string(), rules)]
    }

    fn compute(&self, target: &str, rules: bool) -> HashSet<String> {
        if rules || name_of(target) != "README.md" {
            let exists = self.repo.files.contains(target);
            return numbers(
                &if exists {
                    self.text(target)
                } else {
                    String::new()
                },
                rules,
            );
        }
        let folder = parent(target);
        let parts = self
            .repo
            .files
            .iter()
            .filter(|f| parent(f) == folder && f.ends_with(".md"));
        parts.flat_map(|p| numbers(&self.text(p), false)).collect()
    }
}

fn reference(targets: &mut Targets, path: &str, u: &Use) -> Option<Problem> {
    let rule = RULE.captures(&u.text).map(|c| c[1].to_string());
    if let Some(n) = rule.filter(|_| name_of(&u.target) == "AGENTS.md")
        && !targets.numbered(&u.target, true).contains(&n)
    {
        let message = format!("\"rule {n}\" is not a rule in AGENTS.md");
        return Some(problem(path, u.line as i64, "S-7", message));
    }
    let n = SECTION.captures(&u.text)?[1].to_string();
    if !u.target.ends_with(".md") || targets.numbered(&u.target, false).contains(&n) {
        return None;
    }
    let message = format!("\"§{n}\" is not a numbered heading in {}", u.target);
    Some(problem(path, u.line as i64, "S-7", message))
}

pub fn numbered(repo: &Repo) -> Vec<Problem> {
    let mut targets = Targets {
        repo,
        cache: HashMap::new(),
    };
    let mut found = Vec::new();
    for (path, text) in repo.texts().iter() {
        for u in uses(path, text) {
            found.extend(reference(&mut targets, path, &u));
        }
    }
    found
}

fn superseded(repo: &Repo) -> HashSet<String> {
    let sql = "SELECT path FROM files WHERE status = 'superseded'";
    let found = repo.db.prepare(sql).and_then(|mut s| {
        s.query_map([], |r| r.get::<_, String>(0))?
            .collect::<Result<HashSet<_>, _>>()
    });
    found.unwrap_or_default()
}

pub fn superseded_links(repo: &Repo) -> Vec<Problem> {
    let old = superseded(repo);
    let p = &repo.settings.places;
    let skipped = [
        format!("{}/", bare(&p.sessions)),
        format!("{}/", bare(&p.requests)),
    ];
    let decisions = format!("{}/", bare(&p.adrs));
    let mut found = Vec::new();
    for (path, text) in repo.texts().iter() {
        let rel = path.strip_prefix(&decisions);
        let listed = rel.is_some_and(|r| {
            crate::filing::adr::is_split_page(r) || r == "README.md" || r.ends_with("/README.md")
        });
        if listed || old.contains(path) || starts_with_any(path, &skipped) {
            continue;
        }
        for u in uses(path, text).iter().filter(|u| old.contains(&u.target)) {
            let message = format!("links {}, which is superseded", u.target);
            found.push(problem(path, u.line as i64, "S-11", message));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_in_code_and_outside_are_told_apart_and_targets_resolve_from_the_file() {
        let found = uses(
            "docs/a.md",
            "[rule 1](../AGENTS.md) `[x](y.md)` [web](https://x.io)\n```\n[z](z.md)\n```\n",
        );
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].target.as_str(), found[0].line), ("AGENTS.md", 1));
    }

    #[test]
    fn numbers_come_from_rules_or_numbered_headings() {
        let text = "1. out\n## Rules\n\n1. **One.**\n2. **Two.**\n\n## 3. Three\n";
        assert_eq!(numbers(text, true).len(), 2);
        assert_eq!(numbers(text, false), HashSet::from(["3".to_string()]));
    }
}
