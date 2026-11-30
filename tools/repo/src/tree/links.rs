use crate::markdown::code_lines;
use regex::{Captures, Regex};
use std::sync::LazyLock;

pub type Remap<'a> = &'a dyn Fn(&str, &str) -> (String, String);

pub struct Rewrite<'a> {
    pub from: &'a str,
    pub to: &'a str,
    pub remap: Remap<'a>,
    pub rename_text: bool,
}

static INLINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[([^\]]*)\]\(([^)\s]+)\)").expect("re"));
static CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`]*`").expect("re"));
static DEFINITION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*\[[^\]]+\]:\s+)(\S+)(.*)$").expect("re"));

pub fn dirname(path: &str) -> &str {
    path.rsplit_once('/').map_or(".", |(dir, _)| dir)
}

pub fn normalize(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|last| *last != "..") => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

fn relative(from: &str, to: &str) -> String {
    let from: Vec<&str> = from
        .split('/')
        .filter(|p| !p.is_empty() && *p != ".")
        .collect();
    let to: Vec<&str> = to.split('/').filter(|p| !p.is_empty()).collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let ups = std::iter::repeat_n("..", from.len() - common);
    ups.chain(to[common..].iter().copied())
        .collect::<Vec<_>>()
        .join("/")
}

fn retarget(raw: &str, job: &Rewrite) -> String {
    let external = ["http:", "https:", "mailto:", "#"]
        .iter()
        .any(|p| raw.starts_with(p));
    if external {
        return raw.into();
    }
    let mut pieces = raw.split('#');
    let path = pieces.next().unwrap_or("");
    let anchor = pieces.next().unwrap_or("");
    let joined = normalize(&format!("{}/{path}", dirname(job.from)));
    let (target, anchor) = (job.remap)(&joined, anchor);
    let mut next = relative(dirname(job.to), &target);
    if next.is_empty() {
        next.push('.');
    }
    if path.ends_with('/') {
        next.push('/');
    }
    if !anchor.is_empty() {
        next = format!("{next}#{anchor}");
    }
    next
}

fn inline(captures: &Captures, job: &Rewrite) -> String {
    let (text, raw) = (&captures[1], &captures[2]);
    let next = retarget(raw, job);
    if next == raw {
        return captures[0].into();
    }
    let shown = if job.rename_text && text == raw {
        &next
    } else {
        text
    };
    format!("[{shown}]({next})")
}

fn plain(part: &str, job: &Rewrite) -> String {
    INLINE
        .replace_all(part, |c: &Captures| inline(c, job))
        .into_owned()
}

fn rewrite_line(line: &str, job: &Rewrite) -> String {
    if let Some(m) = DEFINITION.captures(line) {
        return format!("{}{}{}", &m[1], retarget(&m[2], job), &m[3]);
    }
    let mut out = String::new();
    let mut last = 0;
    for code in CODE.find_iter(line) {
        out.push_str(&plain(&line[last..code.start()], job));
        out.push_str(code.as_str());
        last = code.end();
    }
    out.push_str(&plain(&line[last..], job));
    out
}

pub fn rewrite_links(text: &str, job: &Rewrite) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    let code = code_lines(&lines);
    lines
        .iter()
        .zip(code)
        .map(|(line, in_code)| {
            if in_code {
                (*line).to_string()
            } else {
                rewrite_line(line, job)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
