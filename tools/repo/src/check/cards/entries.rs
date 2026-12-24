use super::problem;
use crate::check::{Problem, Repo, git};
use crate::pocs::Card;

const FILES: [&str; 2] = ["README.md", "run"];
const FOLDERS: [&str; 4] = ["src", "inputs", "results", "attempts"];
fn children<'a>(repo: &'a Repo, folder: &str) -> (Vec<&'a str>, Vec<&'a str>) {
    let inside = |p: &&'a str| {
        p.strip_prefix(folder)
            .and_then(|r| r.strip_prefix('/'))
            .is_some_and(|r| !r.is_empty() && !r.contains('/'))
    };
    let mut files: Vec<&str> = repo.files.iter().copied().filter(inside).collect();
    let mut folders: Vec<&str> = repo.folders.iter().copied().filter(inside).collect();
    files.sort_unstable();
    folders.sort_unstable();
    (files, folders)
}

pub fn top(repo: &Repo, place: &str) -> Vec<Problem> {
    let (files, folders) = children(repo, place);
    let mut problems: Vec<Problem> = files
        .into_iter()
        .filter(|f| !f.ends_with("/README.md"))
        .map(|f| {
            problem(
                f,
                0,
                "S-24",
                format!("a file at the top of {place}/; each POC is a folder with its card"),
            )
        })
        .collect();
    problems.extend(
        folders
            .into_iter()
            .filter(|f| !repo.files.contains(format!("{f}/README.md").as_str()))
            .map(|f| problem(f, 0, "S-24", "a POC folder with no card, README.md".into())),
    );
    problems
}

const STRAY: &str =
    "not an entry a POC folder holds: README.md, run, src/, inputs/, results/, attempts/";

fn name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or_default()
}

fn strays(files: &[&str], folders: &[&str]) -> Vec<Problem> {
    let files = files.iter().filter(|f| !FILES.contains(&name(f)));
    let folders = folders.iter().filter(|f| !FOLDERS.contains(&name(f)));
    files
        .chain(folders)
        .map(|f| problem(f, 0, "S-24", STRAY.into()))
        .collect()
}

fn attempts(repo: &Repo, card: &Card, files: &[&str]) -> Vec<Problem> {
    let under = format!("{}/attempts/", card.folder);
    let tried: Vec<&str> = repo
        .files
        .iter()
        .copied()
        .filter(|f| f.starts_with(&under))
        .collect();
    let mut problems: Vec<Problem> = tried
        .iter()
        .filter(|f| {
            let rest = &f.as_bytes()[under.len()..];
            !(rest.len() == 4 && rest.ends_with(b".md") && rest[0].is_ascii_lowercase())
        })
        .map(|f| {
            problem(
                f,
                0,
                "S-24",
                "an attempt is attempts/<a>.md, one letter".into(),
            )
        })
        .collect();
    if !tried.is_empty() && !files.iter().any(|f| name(f) == "run") {
        let why = "attempts exist and there is no run".into();
        problems.push(problem(&card.path, 0, "S-24", why));
    }
    problems
}

fn landed(repo: &Repo, folder: &str, code: &str) -> bool {
    let full = code.len() == 40 && code.bytes().all(|b| b.is_ascii_hexdigit());
    let main = &repo.settings.branches.main;
    full && git::out(&["merge-base", "--is-ancestor", code, main]).is_some()
        && git::out(&["cat-file", "-e", &format!("{code}:{folder}/src")]).is_some()
}

fn code(repo: &Repo, card: &Card) -> Option<Problem> {
    let has_src = repo
        .folders
        .contains(format!("{}/src", card.folder).as_str());
    let code = card.text("code");
    let state = card.text("state");
    let why = if has_src && !code.is_empty() {
        "src/ is still here and code is set; the close removes src/"
    } else if !has_src && code.is_empty() && !state.is_empty() && state != "running" {
        "src/ is gone and code names no commit"
    } else if !code.is_empty() && !landed(repo, &card.folder, &code) {
        "code is not a full commit on main that holds src/"
    } else {
        return None;
    };
    Some(problem(&card.path, 0, "S-24", why.into()))
}

pub fn entries(repo: &Repo, card: &Card) -> Vec<Problem> {
    let (files, folders) = children(repo, &card.folder);
    let mut problems = strays(&files, &folders);
    problems.extend(attempts(repo, card, &files));
    problems.extend(code(repo, card));
    problems
}
