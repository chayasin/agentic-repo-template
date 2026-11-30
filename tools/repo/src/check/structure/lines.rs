use super::shared::{name_of, problem};
use crate::check::{Problem, Repo};
use rayon::prelude::*;
use std::path::Path;

fn is_test_file(path: &str) -> bool {
    name_of(path) == "tests.rs" || path.starts_with("tests/") || path.contains("/tests/")
}

fn is_source(path: &str, extensions: &[String]) -> bool {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    extensions.iter().any(|e| e == ext)
}

fn count(root: &Path, path: &str) -> Option<usize> {
    let text = std::fs::read_to_string(root.join(path)).ok()?;
    Some(text.lines().count())
}

pub fn check(repo: &Repo) -> Vec<Problem> {
    let rules = &repo.settings.structure.file_lines;
    let paths: Vec<&str> = repo
        .tree
        .files
        .iter()
        .map(|e| e.path.as_str())
        .filter(|p| is_source(p, &rules.extensions) && !repo.settings.is_owner(p))
        .collect();
    let root = &repo.root;
    let (limit, test_limit) = (rules.limit, rules.test_limit);
    let mut problems: Vec<Problem> = paths
        .par_iter()
        .filter_map(|p| {
            let lines = count(root, p)?;
            let max = if is_test_file(p) { test_limit } else { limit };
            let message = format!("{lines} lines, over the limit of {max}");
            (lines > max).then(|| problem(p, 0, "S-17", message))
        })
        .collect();
    problems.sort_by(|a, b| a.path.cmp(&b.path));
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_files_are_under_tests_folders_or_tests_modules() {
        assert!(is_test_file("tools/repo/tests/a.rs"));
        assert!(is_test_file("tests/a.rs"));
        assert!(is_test_file("tools/repo/src/queries/tests.rs"));
        assert!(!is_test_file("tools/repo/src/queries.rs"));
        assert!(!is_test_file("tools/repo/src/attests.rs"));
    }

    #[test]
    fn only_source_extensions_count() {
        let ext = vec!["rs".to_string(), "ts".to_string()];
        assert!(is_source("a/b.rs", &ext));
        assert!(!is_source("a/b.md", &ext));
        assert!(!is_source("a/rs", &ext));
    }
}
