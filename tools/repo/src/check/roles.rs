use super::{Problem, Repo};
use crate::roles::{folder, names, read};

fn problem(path: String, message: String) -> Problem {
    Problem {
        path,
        line: 0,
        check: "S-19",
        message,
    }
}

pub fn check(repo: &Repo) -> Vec<Problem> {
    let folder = folder(repo.settings);
    names(repo.root, &folder)
        .into_iter()
        .filter_map(|name| {
            let file = format!("{folder}/{name}.md");
            match read(repo.root, &folder, &name) {
                Err(why) => {
                    let why = why.strip_prefix(&format!("{file}: ")).unwrap_or(&why);
                    Some(problem(file, format!("the role file does not read: {why}")))
                }
                Ok(role) if role.name != name => Some(problem(
                    file,
                    format!("name {} is not the file's name, {name}", role.name),
                )),
                Ok(_) => None,
            }
        })
        .collect()
}
