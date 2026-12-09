use super::fallback;
use super::inbox;

pub fn fileable(raw_line: &str) -> bool {
    fallback::line_of(raw_line, 0, "").is_some()
}

pub fn notice(cwd: &std::path::Path) -> Option<String> {
    let dir = inbox::common_dir(cwd)?;
    let path = dir.join(inbox::FALLBACK);
    let mut files = fallback::leftovers(&dir);
    files.push(path.clone());
    let text = fallback::read_all(&files);
    let all: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let by_hand = all.iter().filter(|l| !fileable(l)).count();
    let fileable_n = all.len() - by_hand;
    let mut parts = Vec::new();
    if fileable_n > 0 {
        parts.push(format!(
            "{fileable_n} message(s) wait in {}: run `just request --flush` to file them",
            path.display()
        ));
    }
    if by_hand > 0 {
        parts.push(format!(
            "{by_hand} message(s) in {} could not be read, so `just request --flush` cannot file them: file them by hand, then delete them from that file",
            path.display()
        ));
    }
    let left = fallback::leftovers(&dir).len();
    if left > 0 {
        parts.push(format!(
            "{left} leftover file(s) {}.filing-* from an interrupted flush are counted above; a flush folds them in",
            inbox::FALLBACK
        ));
    }
    (!parts.is_empty()).then(|| parts.join("; "))
}
