use super::{Problem, Repo};
use rayon::prelude::*;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

const MARKERS: [&[u8]; 3] = [b"<<<<<<<", b"|||||||", b">>>>>>>"];

fn is_marker(line: &[u8]) -> bool {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    MARKERS.iter().any(|m| {
        line.strip_prefix(*m)
            .is_some_and(|rest| rest.is_empty() || rest[0] == b' ')
    })
}

fn first_marker(source: impl Read) -> std::io::Result<Option<i64>> {
    let mut reader = BufReader::new(source);
    let mut line = Vec::new();
    let mut n: i64 = 0;
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            return Ok(None);
        }
        n += 1;
        if is_marker(&line) {
            return Ok(Some(n));
        }
    }
}

fn problem(path: &str, line: i64, message: String) -> Problem {
    Problem {
        path: path.into(),
        line,
        check: "S-30",
        message,
    }
}

fn judged(root: &Path, path: &str) -> Option<Problem> {
    if path.ends_with(".rej") {
        return Some(problem(
            path,
            0,
            "a rejected hunk left by a merge or patch".into(),
        ));
    }
    let scanned = std::fs::File::open(root.join(path)).and_then(first_marker);
    match scanned {
        Ok(Some(line)) => Some(problem(
            path,
            line,
            "a conflict marker left by a merge".into(),
        )),
        Ok(None) => None,
        Err(e) => Some(problem(
            path,
            0,
            format!("not read for conflict markers: {e}"),
        )),
    }
}

pub fn check(repo: &Repo) -> Vec<Problem> {
    let (root, settings) = (repo.root, repo.settings);
    let mut found: Vec<Problem> = repo
        .tree
        .files
        .par_iter()
        .filter(|e| !settings.is_owner(&e.path))
        .filter_map(|e| judged(root, &e.path))
        .collect();
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &[u8]) -> Option<i64> {
        first_marker(text).expect("read")
    }

    #[test]
    fn a_marker_opens_a_line_and_stands_alone_or_before_a_space() {
        let open = "<".repeat(7);
        let close = ">".repeat(7);
        let text = format!("a\n{open} HEAD\nb\n=======\nc\n{close} main\n");
        assert_eq!(at(text.as_bytes()), Some(2));
        assert_eq!(at(format!("x {open} y\n{open}x\n").as_bytes()), None);
        assert_eq!(at(format!("{close}\r\n").as_bytes()), Some(1));
        assert_eq!(at(b"=======\n"), None);
    }

    #[test]
    fn a_marker_after_bytes_that_are_not_utf8_is_found() {
        let mut text = vec![0xff, 0xfe, b'\n'];
        text.extend("|".repeat(7).as_bytes());
        text.extend(b" base\n");
        assert_eq!(at(&text), Some(2));
    }
}
