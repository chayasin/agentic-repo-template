use super::hook;
use super::text;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

pub const INBOX: &str = "repo-inbox";
pub const FALLBACK: &str = "repo-inbox.fallback.jsonl";

pub fn common_dir(cwd: &Path) -> Option<PathBuf> {
    let out = Command::new("git")
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .current_dir(cwd)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    (out.status.success() && !text.is_empty()).then(|| PathBuf::from(text))
}

pub fn line(session: &str, at: &str, prompt: &str) -> String {
    let (s, a, p) = (hook::quote(session), hook::quote(at), hook::quote(prompt));
    format!("{{\"session_id\":{s},\"at\":{a},\"prompt\":{p}}}\n")
}

pub fn store(dir: &Path, text: &str) -> std::io::Result<()> {
    let waiting = dir.join(INBOX);
    let tmp = waiting.join("tmp");
    fs::create_dir_all(&tmp)?;
    let nanos = std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_nanos());
    for n in 0..1000 {
        let name = format!("{nanos}-{}-{n}.json", std::process::id());
        let made = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(tmp.join(&name));
        match made {
            Ok(mut file) => {
                file.write_all(text.as_bytes())?;
                return fs::rename(tmp.join(&name), waiting.join(&name));
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::other("no free name in the inbox"))
}

pub fn waiting(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(dir.join(INBOX))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "json"))
        .collect();
    found.sort();
    found
}

pub fn append(path: &Path, text: &str) -> std::io::Result<()> {
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(text.as_bytes())
}

fn kept(dir: Option<&Path>, text: &str) {
    let beside = dir.map(|d| d.join(FALLBACK));
    let elsewhere = std::env::temp_dir().join(FALLBACK);
    let placed = beside.is_some_and(|p| append(&p, text).is_ok());
    if !placed {
        let _ = append(&elsewhere, text);
    }
}

const MACHINE: [&str; 6] = [
    "<task-notification>",
    "<system-reminder>",
    "<command-name>",
    "<command-message>",
    "<local-command-stdout>",
    "<local-command-caveat>",
];

fn machine_made(prompt: &str) -> bool {
    let start = prompt.trim_start();
    MACHINE.iter().any(|tag| start.starts_with(tag))
}

pub fn capture(cwd: &Path, raw: &str) {
    let at = text::now_utc();
    let dir = common_dir(cwd);
    let fields = hook::strings(raw).unwrap_or_default();
    let get = |key: &str| {
        fields
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    };
    let Some(prompt) = get("prompt") else {
        let unread = format!(
            "{{\"at\":{},\"raw\":{}}}\n",
            hook::quote(&at),
            hook::quote(raw)
        );
        return kept(dir.as_deref(), &unread);
    };
    if prompt.trim().is_empty() || machine_made(prompt) {
        return;
    }
    let text = line(get("session_id").unwrap_or(""), &at, prompt);
    let written = dir.as_ref().is_some_and(|d| store(d, &text).is_ok());
    if !written {
        kept(dir.as_deref(), &text);
    }
}

pub fn run() {
    let mut raw = Vec::new();
    let _ = std::io::stdin().lock().read_to_end(&mut raw);
    let here = std::env::current_dir().unwrap_or_default();
    capture(&here, &String::from_utf8_lossy(&raw));
}

pub fn fallback_notice(cwd: &Path) -> Option<String> {
    let path = common_dir(cwd)?.join(FALLBACK);
    let text = fs::read_to_string(&path).ok()?;
    let lines = text.lines().filter(|l| !l.trim().is_empty()).count();
    (lines > 0).then(|| {
        format!(
            "{lines} message(s) could not be captured or filed and wait in {}: file them by hand, then delete the file",
            path.display()
        )
    })
}
