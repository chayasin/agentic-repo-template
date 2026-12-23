use super::super::front::split;
use regex::Regex;
use std::sync::LazyLock;

const SECTIONS: [&str; 4] = ["## Built", "## Decisions", "## Lessons", "## Numbers"];

static ID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b([a-z]+-\d+|[A-Z]{1,3}-\d+|msg-\d{8}-\d+|[0-9a-f]{7,40})\b").expect("re")
});

fn is_item(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("- ")
        || line
            .split_once(". ")
            .is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

fn title_fault(body: &str, n: Option<u32>) -> Option<String> {
    let first = body.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let want = n.map(|n| format!("# {n:02} — "));
    match want {
        Some(w) if !first.starts_with(&w) => Some(format!("the title is not \"{w}<title>\"")),
        _ => None,
    }
}

pub fn faults(text: &str, n: Option<u32>) -> Vec<String> {
    let Some(front) = split(text) else {
        return vec!["no header between --- lines".to_owned()];
    };
    let mut found: Vec<String> = title_fault(front.body, n).into_iter().collect();
    let headings: Vec<&str> = front
        .body
        .lines()
        .filter(|l| l.starts_with("## "))
        .collect();
    let named: Vec<&str> = headings
        .iter()
        .copied()
        .filter(|h| SECTIONS.contains(&h.trim_end()))
        .map(str::trim_end)
        .collect();
    if named != SECTIONS {
        found.push(format!(
            "the sections are not {} in order",
            SECTIONS.join(", ")
        ));
    }
    let mut inside = false;
    for (i, line) in front.body.lines().enumerate() {
        if line.starts_with("## ") {
            inside = SECTIONS.contains(&line.trim_end());
        } else if inside && is_item(line) && !ID.is_match(line) {
            let at = front.first + i64::try_from(i).unwrap_or(0);
            found.push(format!("line {at}: an item that cites no ID"));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "---\nmilestone: M1\n---\n# 01 — Design\n\n## Built\n- The contracts (design-74).\n\n## Decisions\n- adr-11 accepted, msg-20261219-4.\n\n## Lessons\n- lesson-3 kept.\n\n## Numbers\n1. 40 tasks done, 7f62816.\n";

    #[test]
    fn a_chapter_holds_its_four_sections_in_order_each_item_citing_an_id() {
        assert!(
            faults(GOOD, Some(1)).is_empty(),
            "{:?}",
            faults(GOOD, Some(1))
        );
        let bare = GOOD.replace(" (design-74)", "");
        assert_eq!(faults(&bare, Some(1)), ["line 7: an item that cites no ID"]);
        let moved = GOOD.replace("## Lessons", "## Lesson");
        assert_eq!(faults(&moved, Some(1)).len(), 1);
        assert_eq!(
            faults(GOOD, Some(2)),
            ["the title is not \"# 02 — <title>\""]
        );
    }
}
