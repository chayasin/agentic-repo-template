use super::hash;
use super::shared::problem;
use crate::check::{Problem, Repo};
use rayon::prelude::*;

pub struct Found {
    pub line: usize,
    pub text: String,
}

struct Scan {
    c: Vec<char>,
    at: usize,
    line: usize,
}

fn ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl Scan {
    fn peek(&self, ahead: usize) -> char {
        self.c.get(self.at + ahead).copied().unwrap_or('\0')
    }

    fn step(&mut self) {
        if self.peek(0) == '\n' {
            self.line += 1;
        }
        self.at += 1;
    }

    fn quoted(&mut self) {
        self.step();
        while self.at < self.c.len() && self.peek(0) != '"' {
            if self.peek(0) == '\\' {
                self.step();
            }
            self.step();
        }
        self.step();
    }

    fn raw_hashes(&self) -> Option<usize> {
        let hashes = (1..).take_while(|n| self.peek(*n) == '#').count();
        (self.peek(hashes + 1) == '"').then_some(hashes)
    }

    fn raw(&mut self, hashes: usize) {
        self.at += hashes + 2;
        while self.at < self.c.len() {
            let closes = self.peek(0) == '"' && (1..=hashes).all(|n| self.peek(n) == '#');
            self.step();
            if closes {
                self.at += hashes;
                return;
            }
        }
    }

    fn tick(&mut self) {
        if self.peek(1) == '\\' {
            self.at += 3;
            while self.at < self.c.len() && self.peek(0) != '\'' {
                self.at += 1;
            }
            self.at += 1;
        } else if self.peek(2) == '\'' {
            self.at += 3;
        } else {
            self.at += 1;
        }
    }

    fn first_line(&self, from: usize) -> String {
        let text: String = self.c[from..].iter().take_while(|c| **c != '\n').collect();
        text.trim_end().to_string()
    }

    fn block(&mut self) {
        let mut depth = 0;
        while self.at < self.c.len() {
            if self.peek(0) == '/' && self.peek(1) == '*' {
                depth += 1;
                self.at += 2;
            } else if self.peek(0) == '*' && self.peek(1) == '/' {
                depth -= 1;
                self.at += 2;
                if depth == 0 {
                    return;
                }
            } else {
                self.step();
            }
        }
    }
}

pub fn find(text: &str) -> Vec<Found> {
    let mut scan = Scan {
        c: text.chars().collect(),
        at: 0,
        line: 1,
    };
    let mut found = Vec::new();
    while scan.at < scan.c.len() {
        let (here, next) = (scan.peek(0), scan.peek(1));
        let (start, line) = (scan.at, scan.line);
        let before_ident =
            start > 0 && ident(scan.c[start - 1]) && !matches!(scan.c[start - 1], 'b' | 'c');
        if here == '/' && (next == '/' || next == '*') {
            let text = scan.first_line(start);
            if next == '/' {
                while scan.at < scan.c.len() && scan.peek(0) != '\n' {
                    scan.at += 1;
                }
            } else {
                scan.block();
            }
            found.push(Found { line, text });
        } else if here == '"' {
            scan.quoted();
        } else if here == '\'' {
            scan.tick();
        } else if here == 'r' && !before_ident && scan.raw_hashes().is_some() {
            let hashes = scan.raw_hashes().unwrap_or(0);
            scan.raw(hashes);
        } else {
            scan.step();
        }
    }
    found
}

pub fn check<'a>(repo: &'a Repo) -> Vec<Problem> {
    let paths: Vec<&'a str> = repo
        .tree
        .files
        .iter()
        .map(|e| e.path.as_str())
        .filter(|p| (p.ends_with(".rs") || hash::covers(p)) && !repo.settings.is_owner(p))
        .collect();
    let read = |p: &&'a str| {
        std::fs::read_to_string(repo.root.join(p))
            .ok()
            .map(|t| (*p, t))
    };
    let texts: Vec<(&str, String)> = paths.par_iter().filter_map(read).collect();
    let mut problems = Vec::new();
    for (path, text) in texts {
        let found = if path.ends_with(".rs") {
            find(&text)
        } else {
            hash::find(&text)
        };
        for f in found {
            problems.push(problem(path, f.line as i64, "comments", f.text));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<(usize, String)> {
        find(text).into_iter().map(|f| (f.line, f.text)).collect()
    }

    #[test]
    fn line_doc_and_block_comments_are_found_with_their_line() {
        let text = "let a = 1; // one\n/// doc\n//! inner\n/* b\nc */\nfn x() {}\n/** d */";
        let found = lines(text);
        let got: Vec<usize> = found.iter().map(|f| f.0).collect();
        assert_eq!(got, vec![1, 2, 3, 4, 7]);
        assert_eq!(found[0].1, "// one");
        assert_eq!(found[3].1, "/* b");
    }

    #[test]
    fn nested_blocks_run_to_their_last_close() {
        assert_eq!(lines("/* a /* b */ c */ let x = 1; // z").len(), 2);
    }

    #[test]
    fn strings_chars_raw_strings_and_lifetimes_hide_slashes() {
        let text = "let a = \"http://x\";\nlet b = '/';\nlet c = r#\"// no \" still\"#;\nlet d = b\"//\";\nlet h = cr#\"// c\"#;\nfn f<'a>(x: &'a str) -> &'a str { x }\nlet e = '\\'';\nlet g = \"\\\"//\";\n";
        assert!(find(text).is_empty(), "{:?}", lines(text));
    }

    #[test]
    fn a_comment_after_a_lifetime_or_a_string_is_still_found() {
        let found = lines("fn f<'a>() {} // x\nlet s = \"a\"; /* y */\n");
        assert_eq!(found.len(), 2);
    }
}
