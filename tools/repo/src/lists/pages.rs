use super::Lists;
use super::text::framed;

pub struct Group {
    pub heading: String,
    pub lines: Vec<String>,
}

const FRAME: usize = 8;

pub fn slug(text: &str) -> String {
    let dashed: String = text
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let parts: Vec<&str> = dashed.split('-').filter(|p| !p.is_empty()).collect();
    if parts.is_empty() {
        "list".into()
    } else {
        parts.join("-")
    }
}

fn block(group: &Group) -> String {
    let lines = group.lines.join("\n");
    if group.heading.is_empty() {
        lines
    } else {
        format!("## {}\n\n{lines}", group.heading)
    }
}

pub fn whole(groups: &[Group]) -> String {
    let blocks: Vec<String> = groups.iter().map(block).collect();
    blocks.join("\n\n")
}

pub struct Page {
    pub name: String,
    pub title: String,
    pub lines: Vec<String>,
}

pub fn pages(stem: &str, groups: &[Group], size: usize) -> Vec<Page> {
    let mut found = Vec::new();
    for group in groups {
        let chunks: Vec<&[String]> = group.lines.chunks(size.max(1)).collect();
        for (i, chunk) in chunks.iter().enumerate() {
            let tail = if chunks.len() > 1 {
                format!("-{}", i + 1)
            } else {
                String::new()
            };
            let heading = if group.heading.is_empty() {
                "list"
            } else {
                &group.heading
            };
            found.push(Page {
                name: format!("{stem}-{}{tail}.md", slug(heading)),
                title: if tail.is_empty() {
                    heading.to_owned()
                } else {
                    format!("{heading}, page {}", i + 1)
                },
                lines: chunk.to_vec(),
            });
        }
    }
    found
}

pub fn page_text(back: &str, note: &str, page: &Page) -> String {
    let head = format!("# {}\n\n[Back to the list]({back})", page.title);
    framed(&head, note, &page.lines.join("\n"))
}

pub fn paged(path: &str, parts: (&str, &str), groups: &[Group], limit: usize) -> Lists {
    let (intro, note) = parts;
    let single = framed(intro, note, &whole(groups));
    if single.lines().count() <= limit {
        return vec![(path.to_owned(), single)];
    }
    let (dir, file) = path.rsplit_once('/').map_or(("", path), |(d, f)| (d, f));
    let stem = file.trim_end_matches(".md");
    let made = pages(stem, groups, limit.saturating_sub(FRAME));
    let index: Vec<String> = made
        .iter()
        .map(|p| format!("- [{}]({}) ({} lines)", p.title, p.name, p.lines.len()))
        .collect();
    let join = |name: &str| {
        if dir.is_empty() {
            name.to_owned()
        } else {
            format!("{dir}/{name}")
        }
    };
    let mut lists = vec![(path.to_owned(), framed(intro, note, &index.join("\n")))];
    lists.extend(
        made.iter()
            .map(|p| (join(&p.name), page_text(file, note, p))),
    );
    lists
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(heading: &str, count: usize) -> Group {
        Group {
            heading: heading.into(),
            lines: (0..count).map(|i| format!("- line {i}")).collect(),
        }
    }

    #[test]
    fn a_short_list_is_one_page_and_a_long_one_splits_by_group_then_by_size() {
        let short = paged("t/a.md", ("I", "N"), &[group("A", 2)], 20);
        assert_eq!(short.len(), 1);
        let long = paged("t/a.md", ("I", "N"), &[group("A b", 2), group("C", 24)], 20);
        let names: Vec<&str> = long.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(names, ["t/a.md", "t/a-a-b.md", "t/a-c-1.md", "t/a-c-2.md"]);
        assert!(long.iter().all(|(_, t)| t.lines().count() <= 20));
        assert!(long[1].1.contains("[Back to the list](a.md)"));
    }
}
