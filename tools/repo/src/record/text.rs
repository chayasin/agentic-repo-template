use regex::Regex;
use std::io::Write;
use std::path::Path;
use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

static RUNS: LazyLock<Regex> = LazyLock::new(|| Regex::new("[^a-z0-9]+").expect("re"));

pub fn slug_of(title: &str, max: usize) -> Result<String, String> {
    let dashed = RUNS.replace_all(&title.to_lowercase(), "-").into_owned();
    let slug = dashed.trim_matches('-');
    if slug.is_empty() {
        return Err(
            "the title needs at least one letter or digit a-z, 0-9, for the file name".into(),
        );
    }
    Ok(cut(slug, max))
}

fn cut(slug: &str, max: usize) -> String {
    if slug.len() <= max {
        return slug.to_owned();
    }
    let head = &slug[..max];
    let at_word = slug.as_bytes()[max] == b'-';
    let kept = match head.rfind('-') {
        Some(i) if !at_word && i > 0 => &head[..i],
        _ => head,
    };
    kept.trim_matches('-').to_owned()
}

pub fn date_of(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

pub fn today() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    date_of(i64::try_from(secs / 86_400).unwrap_or(0))
}

pub fn now_utc() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    stamp_of(secs)
}

pub fn stamp_of(secs: u64) -> String {
    let (h, m, s) = (secs % 86_400 / 3600, secs % 3600 / 60, secs % 60);
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    format!("{}T{h:02}:{m:02}:{s:02}Z", date_of(days))
}

pub fn relative(from: &str, to: &str) -> String {
    let split = |p: &'_ str| -> Vec<String> {
        p.split('/')
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect()
    };
    let (a, b) = (split(from), split(to));
    let common = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let mut parts = vec!["..".to_owned(); a.len() - common];
    parts.extend(b[common..].iter().cloned());
    if parts.is_empty() {
        ".".to_owned()
    } else {
        parts.join("/")
    }
}

pub fn names(dir: &Path, pattern: &Regex) -> Result<Vec<String>, String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut found: Vec<String> = entries
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| pattern.is_match(name))
        .collect();
    found.sort();
    Ok(found)
}

pub fn create(root: &Path, path: &str, text: &str) -> Result<(), String> {
    if let Some(parent) = root.join(path).parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{path}: {e}"))?;
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join(path))
        .map_err(|e| format!("{path}: {e}"))?;
    file.write_all(text.as_bytes())
        .map_err(|e| format!("{path}: {e}"))
}

pub fn read(root: &Path, path: &str) -> Result<String, String> {
    std::fs::read_to_string(root.join(path)).map_err(|e| format!("{path}: {e}"))
}

pub fn replace(root: &Path, path: &str, text: &str) -> Result<(), String> {
    std::fs::write(root.join(path), text).map_err(|e| format!("{path}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_become_dates() {
        assert_eq!(date_of(0), "1970-01-01");
        assert_eq!(date_of(19_723), "2024-01-01");
        assert_eq!(date_of(19_782), "2024-02-29");
    }

    #[test]
    fn a_slug_keeps_a_to_z_and_digits_and_refuses_none() {
        assert_eq!(
            slug_of("Which colour? (2)", 60).expect("slug"),
            "which-colour-2"
        );
        assert!(slug_of("ไหม", 60).is_err());
    }

    #[test]
    fn a_long_slug_is_cut_at_a_word_boundary() {
        assert_eq!(slug_of("aaa bbb ccc ddd", 9).expect("slug"), "aaa-bbb");
        assert_eq!(slug_of("aaa bbb ccc", 7).expect("slug"), "aaa-bbb");
        assert_eq!(slug_of("abcdefghij kl", 5).expect("slug"), "abcde");
    }

    #[test]
    fn relative_goes_up_then_down() {
        assert_eq!(
            relative("records/questions", "records/requests"),
            "../requests"
        );
        assert_eq!(relative("a", "a"), ".");
    }
}
