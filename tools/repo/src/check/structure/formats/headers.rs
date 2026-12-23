use super::front::{cards, files_in, read, split};
use crate::check::structure::shared::problem;
use crate::check::{Problem, Repo};
use crate::contracts::Judge;

struct Format<'a> {
    paths: Vec<&'a str>,
    schema: &'static str,
    check: &'static str,
    what: &'static str,
    unread_said: bool,
}

fn formats<'a>(repo: &'a Repo) -> [Format<'a>; 4] {
    let places = &repo.settings.places;
    [
        Format {
            paths: files_in(repo, places.roles_folder()),
            schema: "repo-role",
            check: "S-19",
            what: "role file",
            unread_said: true,
        },
        Format {
            paths: files_in(repo, places.kinds_folder()),
            schema: "repo-kind",
            check: "S-20",
            what: "kind file",
            unread_said: true,
        },
        Format {
            paths: files_in(repo, places.areas_folder()),
            schema: "repo-area",
            check: "S-21",
            what: "area file",
            unread_said: false,
        },
        Format {
            paths: cards(repo),
            schema: "repo-poc",
            check: "S-24",
            what: "POC card",
            unread_said: false,
        },
    ]
}

fn judged(judge: &Judge, format: &Format, text: &str) -> Vec<String> {
    let unread = |why: String| {
        if format.unread_said {
            Vec::new()
        } else {
            vec![why]
        }
    };
    let Some(front) = split(text) else {
        return unread("no header between --- lines".into());
    };
    match front.head {
        Err(e) => unread(format!("the header is not YAML: {e}")),
        Ok(value) => judge
            .errors(format.schema, &value)
            .unwrap_or_default()
            .into_iter()
            .map(|e| format!("{}.json refuses the header: {e}", format.schema))
            .collect(),
    }
}

pub fn check(repo: &Repo, judge: &Judge) -> Vec<Problem> {
    let mut problems = Vec::new();
    for format in formats(repo) {
        for path in &format.paths {
            let text = read(repo, path);
            let messages = judged(judge, &format, &text);
            problems.extend(
                messages
                    .into_iter()
                    .map(|m| problem(path, 1, format.check, format!("{}: {m}", format.what))),
            );
        }
    }
    problems
}
