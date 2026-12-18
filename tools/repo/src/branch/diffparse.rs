pub(super) type Span = (usize, usize);

#[derive(Clone, Copy)]
pub(super) enum Spot {
    Line(usize),
    Start,
    End(usize),
}

pub(super) fn covers((at, len): Span, spot: Spot) -> bool {
    match spot {
        Spot::Line(l) => len > 0 && at <= l && l < at + len,
        Spot::Start => (len > 0 && at == 1) || (len == 0 && at == 0),
        Spot::End(n) => (len > 0 && at + len > n) || (len == 0 && at >= n),
    }
}

pub(super) struct Hunk {
    pub(super) context: Option<String>,
    pub(super) before: Option<String>,
    pub(super) changes: Vec<String>,
    pub(super) after: Option<String>,
    pub(super) old: Span,
    pub(super) new: Span,
}

impl Hunk {
    pub(super) fn spots(&self) -> (Spot, Spot) {
        let span = self.old;
        let last = (span.0 + span.1).saturating_sub(1);
        let before = self
            .before
            .as_ref()
            .map_or(Spot::Start, |_| Spot::Line(span.0));
        let after = self
            .after
            .as_ref()
            .map_or(Spot::End(last), |_| Spot::Line(last));
        (before, after)
    }
}

pub(super) struct File {
    pub(super) head: Vec<String>,
    pub(super) hunks: Vec<Hunk>,
    pub(super) binary: bool,
}

pub(super) fn span(text: &str) -> Span {
    let (at, len) = text.split_once(',').unwrap_or((text, "1"));
    (at.parse().unwrap_or(0), len.parse().unwrap_or(0))
}

pub(super) fn hunk(header: &str, lines: &[&str]) -> Hunk {
    let (ranges, context) = header.split_once(" @@").unwrap_or((header, ""));
    let mut spans = ranges.split(' ');
    let old = span(spans.next().unwrap_or("").trim_start_matches('-'));
    let new = span(spans.next().unwrap_or("").trim_start_matches('+'));
    let lead = lines.iter().take_while(|l| l.starts_with(' ')).count();
    let trail = lines
        .iter()
        .skip(lead)
        .rev()
        .take_while(|l| l.starts_with(' '))
        .count();
    let words = |slice: &[&str]| {
        (!slice.is_empty()).then(|| {
            slice
                .iter()
                .map(|l| &l[1..])
                .collect::<Vec<&str>>()
                .join("\n")
        })
    };
    Hunk {
        context: Some(context.trim().to_owned()).filter(|c| !c.is_empty()),
        before: words(&lines[..lead]),
        changes: lines[lead..lines.len() - trail]
            .iter()
            .map(|l| (*l).to_owned())
            .collect(),
        after: words(&lines[lines.len() - trail..]),
        old,
        new,
    }
}

pub(super) type Open<'a> = Option<(String, Vec<&'a str>)>;

pub(super) fn close(files: &mut [File], open: &mut Open) {
    if let (Some((context, lines)), Some(file)) = (open.take(), files.last_mut()) {
        file.hunks.push(hunk(&context, &lines));
    }
}

pub(super) fn place<'a>(files: &mut Vec<File>, open: &mut Open<'a>, line: &'a str) {
    if line.starts_with("diff --git ") {
        files.push(File {
            head: vec![line.to_owned()],
            hunks: Vec::new(),
            binary: false,
        });
    } else if let Some(rest) = line.strip_prefix("@@ ") {
        *open = Some((rest.to_owned(), Vec::new()));
    } else if let Some((_, lines)) = open.as_mut() {
        lines.push(line);
    } else if let Some(file) = files.last_mut() {
        let skipped = ["index ", "--- ", "+++ "];
        if !skipped.iter().any(|s| line.starts_with(s)) {
            file.head.push(line.to_owned());
        }
    }
}

pub(super) fn parse(diff: &str) -> Vec<File> {
    let mut files: Vec<File> = Vec::new();
    let mut open: Open = None;
    for line in diff.lines() {
        if line.starts_with("Binary files ") || line.starts_with("GIT binary patch") {
            if let Some(file) = files.last_mut() {
                file.binary = true;
            }
            continue;
        }
        if line.starts_with("diff --git ") || line.starts_with("@@ ") {
            close(&mut files, &mut open);
        }
        place(&mut files, &mut open, line);
    }
    close(&mut files, &mut open);
    files
}
