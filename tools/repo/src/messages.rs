use regex::Regex;
use std::sync::LazyLock;

static HEADING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^## (R-\d{8}-\d+) · (\d{2}:\d{2})$").expect("re"));
static COUNTER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^messages: (\d+)\s*$").expect("re"));

pub struct Heading {
    pub line: usize,
    pub id: String,
    pub time: String,
}

fn ticks(line: &str) -> usize {
    line.chars().take_while(|c| *c == '`').count()
}

fn bare_fence(line: &str) -> bool {
    ticks(line) >= 3 && line.trim_end_matches('`').is_empty()
}

pub fn headings(text: &str) -> Vec<Heading> {
    let mut open = 0;
    let mut found = Vec::new();
    for (line, content) in text.lines().enumerate() {
        let run = ticks(content);
        if open > 0 {
            if run >= open && bare_fence(content) {
                open = 0;
            }
        } else if run >= 3 {
            open = run;
        } else if let Some(c) = HEADING.captures(content) {
            found.push(Heading {
                line,
                id: c[1].to_owned(),
                time: c[2].to_owned(),
            });
        }
    }
    found
}

pub fn fence_for(words: &str) -> String {
    let longest = words
        .split(|c| c != '`')
        .map(str::len)
        .max()
        .unwrap_or(0)
        .max(2);
    "`".repeat(longest + 1)
}

pub fn section(id: &str, time: &str, words: &str) -> String {
    let fence = fence_for(words);
    let end = if words.ends_with('\n') { "" } else { "\n" };
    format!("## {id} · {time}\n\n{fence}\n{words}{end}{fence}\n")
}

pub fn first_line(body: &str) -> String {
    let after: String = headings(body).first().map_or(String::new(), |h| {
        body.split_inclusive('\n').skip(h.line + 1).collect()
    });
    let line = after
        .lines()
        .find(|l| !l.trim().is_empty() && !bare_fence(l))
        .unwrap_or("");
    line.trim().chars().take(100).collect()
}

pub fn words(text: &str, id: &str) -> Option<String> {
    let all = headings(text);
    let at = all.iter().position(|h| h.id == id)?;
    let end = all.get(at + 1).map_or(usize::MAX, |h| h.line);
    let body: Vec<&str> = text
        .lines()
        .enumerate()
        .skip(all[at].line + 1)
        .take_while(|(n, _)| *n < end)
        .map(|(_, l)| l)
        .filter(|l| !bare_fence(l))
        .collect();
    Some(body.join("\n").trim().to_string())
}

pub fn counter(text: &str) -> Option<u64> {
    let head = crate::check::header::split(text).0;
    COUNTER.captures(head)?[1].parse().ok()
}

pub fn with_counter(text: &str, count: u64) -> String {
    let (head, body) = crate::check::header::split(text);
    let line = format!("messages: {count}");
    let head = if COUNTER.is_match(head) {
        COUNTER.replace(head, line.as_str()).into_owned()
    } else {
        head.replacen("\n---\n", &format!("\n{line}\n---\n"), 1)
    };
    format!("{head}{body}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fence_is_longer_than_any_run_in_the_words_and_hides_a_fake_heading() {
        let words = "before\n## R-20261130-9 · 10:00\n```\ncode\n```\n";
        assert_eq!(fence_for(words), "````");
        assert_eq!(fence_for("plain"), "```");
        let text = format!(
            "{}\n{}",
            section("R-20261130-1", "10:02", words),
            section("R-20261130-2", "10:31", "two")
        );
        let ids: Vec<String> = headings(&text).into_iter().map(|h| h.id).collect();
        assert_eq!(ids, ["R-20261130-1", "R-20261130-2"]);
        assert!(text.contains(&format!("\n````\n{words}````\n")));
    }

    #[test]
    fn the_first_line_skips_the_fence_and_the_counter_is_read_and_set() {
        let body = section("R-20261130-1", "10:02", "\n  Make it blue.\nmore");
        assert_eq!(first_line(&body), "Make it blue.");
        let text = format!("---\ndate: \"d\"\nmessages: 2\n---\n{body}");
        assert_eq!(counter(&text), Some(2));
        assert_eq!(counter(&with_counter(&text, 7)), Some(7));
        assert!(with_counter("---\ndate: \"d\"\n---\nx\n", 1).contains("messages: 1\n---\n"));
    }
}
