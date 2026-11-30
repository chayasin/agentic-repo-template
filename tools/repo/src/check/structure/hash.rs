use super::comments::Found;
use super::shared::name_of;

const FILES: [&str; 1] = ["justfile"];
const EXTENSIONS: [&str; 3] = [".yml", ".yaml", ".sh"];

pub fn covers(path: &str) -> bool {
    let name = name_of(path);
    FILES.contains(&name) || EXTENSIONS.iter().any(|e| name.ends_with(e))
}

fn comment_at(line: &str) -> Option<usize> {
    let chars: Vec<char> = line.chars().collect();
    let mut quote = '\0';
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        if quote != '\0' {
            if c == '\\' && quote == '"' {
                at += 1;
            } else if c == quote {
                quote = '\0';
            }
        } else if c == '"' || c == '\'' {
            quote = c;
        } else if c == '{' && chars.get(at + 1) == Some(&'{') {
            at = close(&chars, at);
        } else if c == '#' && (at == 0 || chars[at - 1].is_whitespace()) {
            return Some(at);
        }
        at += 1;
    }
    None
}

fn close(chars: &[char], from: usize) -> usize {
    (from + 2..chars.len().saturating_sub(1))
        .find(|i| chars[*i] == '}' && chars[*i + 1] == '}')
        .map_or(chars.len(), |i| i + 1)
}

pub fn find(text: &str) -> Vec<Found> {
    let mut found = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if index == 0 && line.starts_with("#!") {
            continue;
        }
        if let Some(at) = comment_at(line) {
            let text: String = line.chars().skip(at).collect();
            found.push(Found {
                line: index + 1,
                text: text.trim_end().to_string(),
            });
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<usize> {
        find(text).into_iter().map(|f| f.line).collect()
    }

    #[test]
    fn a_hash_after_a_space_or_at_the_start_is_a_comment() {
        assert_eq!(lines("a # x\n# y\nb\n  #z"), vec![1, 2, 4]);
    }

    #[test]
    fn quotes_just_interpolations_and_shell_hashes_hide_a_hash() {
        let text = "a \"# x\" '#' b\nc {{ d # e }} f\ng ${#h} $# i#j\nk \"\\\"# l\"\n";
        assert!(find(text).is_empty(), "{:?}", lines(text));
    }

    #[test]
    fn only_a_first_line_shebang_is_skipped() {
        assert_eq!(lines("#!/bin/sh\n#!/bin/sh\n"), vec![2]);
    }

    #[test]
    fn the_justfile_and_the_three_extensions_are_covered() {
        for path in ["justfile", "a/b.yml", "c.yaml", "tools/x.sh"] {
            assert!(covers(path), "{path}");
        }
        assert!(!covers("a.md") && !covers("a/justfile.md"));
    }
}
