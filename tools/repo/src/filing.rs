use crate::settings::Filing;
use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;

pub static TASK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([a-z])-(\d+)-[a-z0-9-]+\.md$").expect("re"));
pub static QUESTION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^q-(\d+)-[a-z0-9-]+\.md$").expect("re"));

pub fn base(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub fn span(number: u64, size: u64) -> String {
    let low = number / size * size;
    format!("{low}-{}", low + size - 1)
}

pub fn question_dir(f: &Filing, number: u64) -> String {
    format!("{}/{}", span(number, f.thousands), span(number, f.hundreds))
}

pub fn task_dir(f: &Filing, letter: &str, number: u64) -> String {
    format!("{letter}/{}", question_dir(f, number))
}

pub fn task_parts(path: &str) -> Option<(String, u64)> {
    let c = TASK.captures(base(path))?;
    Some((c[1].to_owned(), c[2].parse().ok()?))
}

pub fn question_number(path: &str) -> Option<u64> {
    QUESTION.captures(base(path))?[1].parse().ok()
}

pub fn dir_of<'a>(place: &str, path: &'a str) -> Option<&'a str> {
    let rest = path.strip_prefix(place)?.strip_prefix('/')?;
    Some(rest.rsplit_once('/').map_or("", |(d, _)| d))
}

pub fn expected_dir(f: &Filing, place: &str, tasks: bool, path: &str) -> Option<String> {
    let dir = if tasks {
        let (letter, number) = task_parts(path)?;
        task_dir(f, &letter, number)
    } else {
        question_dir(f, question_number(path)?)
    };
    dir_of(place, path).map(|_| format!("{place}/{dir}"))
}

pub fn files_under(root: &Path, dir: &str, pattern: &Regex) -> Vec<String> {
    let mut found = Vec::new();
    collect(&root.join(dir), "", pattern, &mut found);
    found.sort();
    found
}

fn collect(dir: &Path, prefix: &str, pattern: &Regex, found: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let rel = format!("{prefix}{name}");
        if entry.path().is_dir() {
            collect(&entry.path(), &format!("{rel}/"), pattern, found);
        } else if pattern.is_match(&name) {
            found.push(rel);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filing() -> Filing {
        Filing {
            thousands: 1000,
            hundreds: 100,
            max_entries: 200,
            page_lines: 150,
            max_slug: 60,
            flat: false,
        }
    }

    #[test]
    fn a_path_follows_from_the_id_alone() {
        let f = filing();
        assert_eq!(task_dir(&f, "d", 3), "d/0-999/0-99");
        assert_eq!(task_dir(&f, "b", 1234), "b/1000-1999/1200-1299");
        assert_eq!(question_dir(&f, 100), "0-999/100-199");
        assert_eq!(
            task_parts("x/b-1234-the-button.md"),
            Some(("b".into(), 1234))
        );
        assert_eq!(question_number("q-12-which.md"), Some(12));
    }

    #[test]
    fn the_edges_of_each_range_fall_in_the_right_folder() {
        let f = filing();
        assert_eq!(task_dir(&f, "d", 99), "d/0-999/0-99");
        assert_eq!(task_dir(&f, "d", 100), "d/0-999/100-199");
        assert_eq!(task_dir(&f, "d", 999), "d/0-999/900-999");
        assert_eq!(task_dir(&f, "d", 1000), "d/1000-1999/1000-1099");
        assert_eq!(question_dir(&f, 1000), "1000-1999/1000-1099");
        assert_eq!(question_dir(&f, 999), "0-999/900-999");
    }

    #[test]
    fn the_expected_folder_is_under_the_place() {
        let f = filing();
        let got = expected_dir(&f, "records/tasks", true, "records/tasks/d-3-x.md");
        assert_eq!(got.as_deref(), Some("records/tasks/d/0-999/0-99"));
        assert_eq!(dir_of("records/tasks", "records/tasks/d-3-x.md"), Some(""));
        assert_eq!(dir_of("records/tasks", "docs/d-3-x.md"), None);
    }
}
