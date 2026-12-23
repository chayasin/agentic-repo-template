use std::collections::HashSet;

pub struct Known<'a> {
    pub files: &'a HashSet<&'a str>,
    pub folders: &'a HashSet<&'a str>,
    pub symbols: &'a HashSet<String>,
}

const NOT_A_PATH: [char; 14] = [
    '<', '>', '{', '}', '*', '?', '$', '|', '…', '#', '@', '=', '(', ' ',
];

fn spans(line: &str) -> impl Iterator<Item = &str> {
    line.split('`').skip(1).step_by(2)
}

fn path_of(span: &str) -> Option<&str> {
    if span.contains(NOT_A_PATH) || !span.contains('/') || span.contains("YYYY") {
        return None;
    }
    let bare = span.split(':').next()?;
    (!bare.is_empty() && !bare.ends_with('/')).then_some(bare)
}

fn symbol_of(span: &str) -> Option<&str> {
    let bare = span.strip_suffix("()").unwrap_or(span);
    let parts: Vec<&str> = bare.split("::").collect();
    let word = |p: &&str| {
        p.chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    };
    (parts.len() > 1 && parts.iter().all(word)).then(|| parts[parts.len() - 1])
}

impl Known<'_> {
    fn has_path(&self, path: &str) -> bool {
        self.files.contains(path) || self.folders.contains(path)
    }

    fn dead(&self, span: &str) -> bool {
        if let Some(path) = path_of(span) {
            let parent = path.rsplit_once('/').map_or("", |(p, _)| p);
            return self.folders.contains(parent) && !self.has_path(path);
        }
        match symbol_of(span) {
            Some(name) => !self.symbols.is_empty() && !self.symbols.contains(name),
            None => false,
        }
    }

    pub fn dead_names(&self, text: &str) -> Vec<(usize, String)> {
        let mut fenced = false;
        let mut found = Vec::new();
        for (i, line) in text.lines().enumerate() {
            if line.trim_start().starts_with("```") {
                fenced = !fenced;
                continue;
            }
            if fenced {
                continue;
            }
            found.extend(
                spans(line)
                    .filter(|s| self.dead(s))
                    .map(|s| (i + 1, s.to_owned())),
            );
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dead_name_is_a_file_gone_from_a_folder_that_exists_or_a_symbol_the_index_lacks() {
        let files: HashSet<&str> = ["tools/repo/src/main.rs"].into();
        let folders: HashSet<&str> = ["tools", "tools/repo", "tools/repo/src"].into();
        let symbols: HashSet<String> = ["run".to_owned()].into();
        let known = Known {
            files: &files,
            folders: &folders,
            symbols: &symbols,
        };
        let text = "`tools/repo/src/main.rs:3` and `tools/repo/src/gone.rs`, `tools/gone/`\n\
            `tools/gone/x.rs`, `owner/name`, `poc/<id>/`, `check::run`, `check::gone()`\n\
            ```\n`tools/old.rs`\n```\n";
        assert_eq!(
            known.dead_names(text),
            [
                (1, "tools/repo/src/gone.rs".to_owned()),
                (2, "check::gone()".to_owned())
            ]
        );
    }
}
