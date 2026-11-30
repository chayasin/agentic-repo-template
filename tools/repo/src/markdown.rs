use regex::Regex;
use std::sync::LazyLock;

pub struct Section {
    pub heading: String,
    pub line: usize,
    pub end_line: usize,
    pub body: String,
}

pub struct Link {
    pub target: String,
    pub anchor: String,
    pub line: usize,
}

pub struct Doc {
    pub title: String,
    pub status: String,
    pub sections: Vec<Section>,
    pub links: Vec<Link>,
}

static HEADING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(#{1,6})\s+(.*)$").expect("re"));
pub static LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[([^\]]*)\]\(([^)\s]+)[^)]*\)").expect("re"));
static DEFINED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*\[[^\]]+\]:\s+(\S+)").expect("re"));
static INLINE_CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`]*`").expect("re"));
static STATUS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Status:\s*\**([a-z]+)").expect("re"));

fn fence_of(line: &str) -> &str {
    let marker = line.chars().next().filter(|c| *c == '`' || *c == '~');
    let Some(c) = marker else { return "" };
    let run = line.len() - line.trim_start_matches(c).len();
    if run >= 3 { &line[..run] } else { "" }
}

pub fn code_lines(lines: &[&str]) -> Vec<bool> {
    let mut fence = String::new();
    lines
        .iter()
        .map(|raw| {
            let trimmed = raw.trim();
            if fence.is_empty() && !fence_of(raw).is_empty() {
                fence = fence_of(raw).to_string();
            } else if !fence.is_empty()
                && trimmed.starts_with(fence.as_str())
                && trimmed.chars().all(|c| c == '`' || c == '~')
            {
                fence.clear();
            } else if fence.is_empty() {
                return false;
            }
            true
        })
        .collect()
}

fn relative_link(raw: &str, line: usize) -> Option<Link> {
    let external = ["http:", "https:", "mailto:", "#"]
        .iter()
        .any(|p| raw.starts_with(p));
    if external {
        return None;
    }
    let (target, anchor) = raw.split_once('#').unwrap_or((raw, ""));
    (!target.is_empty()).then(|| Link {
        target: target.into(),
        anchor: anchor.into(),
        line,
    })
}

pub fn links_on(raw: &str, line: usize) -> Vec<Link> {
    let text = INLINE_CODE.replace_all(raw, "");
    let inline = LINK
        .captures_iter(&text)
        .filter_map(|c| relative_link(&c[2], line));
    let defined = DEFINED
        .captures(raw)
        .and_then(|c| relative_link(&c[1], line));
    inline.chain(defined).collect()
}

fn sections_of(lines: &[&str], code: &[bool]) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    for (index, raw) in lines.iter().enumerate() {
        let heading = (!code[index]).then(|| HEADING.captures(raw)).flatten();
        if let Some(h) = heading {
            sections.push(Section {
                heading: h[2].to_string(),
                line: index + 1,
                end_line: 0,
                body: String::new(),
            });
        } else if sections.is_empty() && !code[index] {
            sections.push(Section {
                heading: String::new(),
                line: index + 1,
                end_line: 0,
                body: String::new(),
            });
        }
    }
    let starts: Vec<usize> = sections.iter().map(|s| s.line).skip(1).collect();
    for (i, section) in sections.iter_mut().enumerate() {
        section.end_line = starts.get(i).map_or(lines.len(), |next| next - 1);
        let from = if section.heading.is_empty() {
            section.line - 1
        } else {
            section.line
        };
        section.body = lines[from.min(section.end_line)..section.end_line].join("\n");
    }
    sections
}

pub fn read_doc(text: &str) -> Doc {
    let lines: Vec<&str> = text.split('\n').collect();
    let code = code_lines(&lines);
    let sections = sections_of(&lines, &code);
    let links = lines
        .iter()
        .enumerate()
        .filter(|(i, _)| !code[*i])
        .flat_map(|(i, raw)| links_on(raw, i + 1))
        .collect();
    let title = sections
        .iter()
        .find(|s| !s.heading.is_empty())
        .map(|s| s.heading.clone())
        .unwrap_or_default();
    let head = lines.iter().take(8).copied().collect::<Vec<_>>().join("\n");
    let status = STATUS
        .captures(&head)
        .map(|c| c[1].to_string())
        .unwrap_or_default();
    Doc {
        title,
        status,
        sections,
        links,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_doc_gives_its_title_status_sections_and_relative_links() {
        let doc = read_doc(
            "# Title\n\n*Status: proposed.*\n\n## Part\nSee [a](a.md#x) and [web](https://x.io).\n",
        );
        assert_eq!(
            (doc.title.as_str(), doc.status.as_str()),
            ("Title", "proposed")
        );
        assert_eq!(
            doc.sections.iter().map(|s| s.line).collect::<Vec<_>>(),
            vec![1, 5]
        );
        assert_eq!(
            (doc.links[0].target.as_str(), doc.links[0].anchor.as_str()),
            ("a.md", "x")
        );
        assert_eq!(doc.links.len(), 1);
    }

    #[test]
    fn links_and_headings_inside_code_are_skipped() {
        let doc = read_doc("# T\n```\n# not a heading\n[x](gone.md)\n```\n`[y](gone.md)`\n");
        assert_eq!(doc.sections.len(), 1);
        assert!(doc.links.is_empty());
    }

    #[test]
    fn a_section_without_a_heading_keeps_its_first_line_and_a_headed_one_does_not() {
        let doc = read_doc("See §1 here\n# T\nbody\n");
        assert_eq!(doc.sections[0].body, "See §1 here");
        assert_eq!(doc.sections[1].body, "body\n");
    }
}
