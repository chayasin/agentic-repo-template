use regex::Regex;
use std::sync::LazyLock;

static TASK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([A-Z]{1,2}|[a-z][a-z0-9]*(-[a-z][a-z0-9]*)*)-(0|[1-9][0-9]*)$").expect("re")
});
static COMMIT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([0-9a-f]{40}|[0-9a-f]{64})$").expect("re"));
static ITEM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d+[.)]|\(\d+\)|[-*])\s").expect("re"));

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counts {
    pub task: String,
    pub round: u32,
    pub must: u32,
    pub should: u32,
    pub carried_from: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    pub verdict: String,
    pub counts: Option<Counts>,
}

pub fn first_word(note: &str) -> &str {
    note.lines()
        .next()
        .and_then(|l| l.split(' ').next())
        .unwrap_or("")
}

fn number(word: Option<&str>, key: &str) -> Option<u32> {
    word?.strip_prefix(key)?.strip_prefix('=')?.parse().ok()
}

fn valid(verdict: &str, c: &Counts) -> bool {
    let findings = c.must + c.should;
    match verdict {
        "approve" => c.must == 0,
        _ => findings > 0 && c.carried_from.is_none(),
    }
}

fn counts(words: &[&str]) -> Option<Counts> {
    if !(4..=5).contains(&words.len()) {
        return None;
    }
    let task = words[0].strip_prefix("task=")?;
    let carried_from = match words.get(4) {
        Some(w) => Some(w.strip_prefix("carried-from=")?.to_owned()),
        None => None,
    };
    let found = Counts {
        task: task.to_owned(),
        round: number(words.get(1).copied(), "round")?,
        must: number(words.get(2).copied(), "must")?,
        should: number(words.get(3).copied(), "should")?,
        carried_from,
    };
    let commit_ok = found
        .carried_from
        .as_deref()
        .is_none_or(|c| COMMIT.is_match(c));
    (TASK.is_match(task) && found.round > 0 && commit_ok).then_some(found)
}

pub fn parse(line: &str) -> Option<Verdict> {
    let words: Vec<&str> = line.split(' ').collect();
    let verdict = (*words.first()?).to_owned();
    if verdict != "approve" && verdict != "changes" {
        return None;
    }
    if words.len() == 1 {
        return Some(Verdict {
            verdict,
            counts: None,
        });
    }
    let found = counts(&words[1..])?;
    valid(&verdict, &found).then_some(Verdict {
        verdict,
        counts: Some(found),
    })
}

pub fn line(verdict: &str, c: &Counts) -> String {
    let carried = c
        .carried_from
        .as_ref()
        .map(|s| format!(" carried-from={s}"))
        .unwrap_or_default();
    format!(
        "{verdict} task={} round={} must={} should={}{carried}",
        c.task, c.round, c.must, c.should
    )
}

pub fn problem(verdict: &str, c: &Counts) -> Option<String> {
    if valid(verdict, c) {
        return None;
    }
    Some(if verdict == "approve" {
        format!(
            "approve with {} must-fix findings; a must-fix blocks approval, so the verdict is changes",
            c.must
        )
    } else {
        "changes with no finding: write each under a MUST FIX or SHOULD FIX line, one list item each".into()
    })
}

fn heading(line: &str) -> Option<&'static str> {
    let word = line
        .trim()
        .trim_end_matches(':')
        .trim()
        .to_ascii_lowercase();
    match word.as_str() {
        "must fix" | "must" => Some("must"),
        "should fix" | "should" => Some("should"),
        "note" | "notes" => Some("note"),
        _ => None,
    }
}

pub fn findings(notes: &str) -> (u32, u32) {
    let (mut must, mut should) = (0, 0);
    let mut under = "";
    for text in notes.lines() {
        if let Some(found) = heading(text) {
            under = found;
            continue;
        }
        if !ITEM.is_match(text) {
            continue;
        }
        match under {
            "must" => must += 1,
            "should" => should += 1,
            _ => {}
        }
    }
    (must, should)
}

pub fn carry(note: &str, from: &str) -> String {
    let (first, rest) = note.split_once('\n').unwrap_or((note, ""));
    let Some(Verdict {
        verdict,
        counts: Some(mut c),
    }) = parse(first.trim_end())
    else {
        return note.to_owned();
    };
    c.carried_from = Some(from.to_owned());
    format!("{}\n{rest}", line(&verdict, &c))
}
