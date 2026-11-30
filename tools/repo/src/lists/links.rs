use super::text::{dirname, normalize, relative};
use crate::markdown::code_lines;
use regex::{Captures, Regex};
use std::sync::LazyLock;

static LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[([^\]]*)\]\(([^)\s]+)\)").expect("re"));
static CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`]*`").expect("re"));
static DEFINITION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*\[[^\]]+\]:\s+)(\S+)(.*)$").expect("re"));

struct Move<'a> {
    from: &'a str,
    to: &'a str,
}

fn rebased(raw: &str, job: &Move) -> Option<String> {
    let external = ["http:", "https:", "mailto:", "#"];
    if external.iter().any(|p| raw.starts_with(p)) {
        return None;
    }
    let mut pieces = raw.split('#');
    let path = pieces.next().unwrap_or("");
    let anchor = pieces.next().unwrap_or("");
    let folder = if path.ends_with('/') { "/" } else { "" };
    let joined = format!("{}/{path}", dirname(job.from));
    let target = normalize(&joined);
    let mut next = relative(dirname(job.to), &target);
    if next.is_empty() {
        next = ".".into();
    }
    let anchored = if anchor.is_empty() {
        String::new()
    } else {
        format!("#{anchor}")
    };
    Some(format!("{next}{folder}{anchored}"))
}

fn link(caps: &Captures, job: &Move) -> String {
    match rebased(&caps[2], job) {
        Some(next) if next != caps[2] => format!("[{}]({next})", &caps[1]),
        _ => caps[0].to_string(),
    }
}

fn plain(part: &str, job: &Move) -> String {
    LINK.replace_all(part, |c: &Captures| link(c, job))
        .into_owned()
}

fn line(text: &str, job: &Move) -> String {
    if let Some(d) = DEFINITION.captures(text) {
        let target = rebased(&d[2], job).unwrap_or_else(|| d[2].to_string());
        return format!("{}{target}{}", &d[1], &d[3]);
    }
    let mut out = String::new();
    let mut last = 0;
    for code in CODE.find_iter(text) {
        out.push_str(&plain(&text[last..code.start()], job));
        out.push_str(code.as_str());
        last = code.end();
    }
    out.push_str(&plain(&text[last..], job));
    out
}

pub fn rebase(text: &str, from: &str, to: &str) -> String {
    let job = Move { from, to };
    let lines: Vec<&str> = text.split('\n').collect();
    let code = code_lines(&lines);
    lines
        .iter()
        .enumerate()
        .map(|(i, l)| {
            if code[i] {
                (*l).to_string()
            } else {
                line(l, &job)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::rebase;

    #[test]
    fn links_are_rewritten_from_one_folder_to_another_and_code_is_left() {
        let text = "See [a](../../../docs/x.md#h) and [w](https://x.io) and `[b](c.md)` [d](d/).\n```\n[e](e.md)\n```\n[k]: f.md";
        let got = rebase(text, "records/sessions/2026-11/s.md", "docs/status.md");
        let want = "See [a](x.md#h) and [w](https://x.io) and `[b](c.md)` [d](../records/sessions/2026-11/d/).\n```\n[e](e.md)\n```\n[k]: ../records/sessions/2026-11/f.md";
        assert_eq!(got, want);
    }
}
