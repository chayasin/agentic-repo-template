use std::process::{Command, Stdio};

pub type Change = (String, String);

pub fn out(args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .args(args)
        .stderr(Stdio::null())
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

pub fn show(commit: &str, path: &str) -> Option<String> {
    out(&["show", &format!("{commit}:{path}")])
}

pub fn in_head(path: &str) -> bool {
    out(&["cat-file", "-e", &format!("HEAD:{path}")]).is_some()
}

pub fn changes(base: &str) -> Vec<Change> {
    let text = out(&["diff", "--name-status", "--no-renames", base]).unwrap_or_default();
    text.lines()
        .filter(|l| !l.is_empty())
        .map(|line| {
            let (status, path) = line.split_once('\t').unwrap_or((line, ""));
            (status.to_owned(), path.to_owned())
        })
        .collect()
}

pub fn status_paths(extra: &[&str]) -> Vec<String> {
    let mut args = vec!["status", "--porcelain"];
    args.extend_from_slice(extra);
    out(&args)
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.get(3..).unwrap_or("").to_owned())
        .collect()
}

pub fn has_line(message: &str, label: &str) -> bool {
    message.lines().any(|line| {
        line.strip_prefix(label)
            .is_some_and(|rest| rest.chars().next().is_some_and(|c| !c.is_whitespace()))
    })
}

pub fn unique(values: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    values
        .into_iter()
        .filter(|v| seen.insert(v.clone()))
        .collect()
}
