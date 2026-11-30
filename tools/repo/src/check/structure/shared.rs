use crate::check::Problem;

pub fn problem(path: &str, line: i64, check: &'static str, message: String) -> Problem {
    Problem {
        path: path.into(),
        line,
        check,
        message,
    }
}

pub fn starts_with_any(path: &str, prefixes: &[String]) -> bool {
    prefixes.iter().any(|p| path.starts_with(p.as_str()))
}

pub fn bare(place: &str) -> &str {
    place.trim_end_matches('/')
}

pub fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(p, _)| p)
}

pub fn name_of(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, n)| n)
}
