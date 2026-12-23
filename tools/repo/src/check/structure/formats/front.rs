use crate::check::Repo;
use serde_json::Value;

pub struct Front<'a> {
    pub head: Result<Value, String>,
    pub body: &'a str,
    pub first: i64,
}

pub fn split(text: &str) -> Option<Front<'_>> {
    let rest = text.strip_prefix("---\n")?;
    let (head, body) = rest.split_once("\n---\n")?;
    let lines = i64::try_from(head.lines().count()).unwrap_or(0);
    Some(Front {
        head: serde_yaml_ng::from_str::<Value>(head).map_err(|e| e.to_string()),
        body,
        first: lines + 3,
    })
}

pub fn read(repo: &Repo, path: &str) -> String {
    std::fs::read_to_string(repo.root.join(path)).unwrap_or_default()
}

pub fn text(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

pub fn list(value: &Value, key: &str) -> Vec<String> {
    let items = value.get(key).and_then(Value::as_array);
    let texts = items.into_iter().flatten().filter_map(Value::as_str);
    texts.map(str::to_owned).collect()
}

pub fn files_in<'a>(repo: &'a Repo, place: &str) -> Vec<&'a str> {
    let folder = format!("{}/", place.trim_end_matches('/'));
    let mut found: Vec<&str> = repo
        .files
        .iter()
        .copied()
        .filter(|p| p.strip_prefix(folder.as_str()).is_some_and(is_entry))
        .collect();
    found.sort_unstable();
    found
}

fn is_entry(rest: &str) -> bool {
    rest.ends_with(".md") && !rest.contains('/') && rest != "README.md"
}

pub fn cards<'a>(repo: &'a Repo) -> Vec<&'a str> {
    let folder = format!(
        "{}/",
        repo.settings.places.pocs_folder().trim_end_matches('/')
    );
    let mut found: Vec<&str> = repo
        .files
        .iter()
        .copied()
        .filter(|p| {
            p.strip_prefix(folder.as_str())
                .and_then(|r| r.strip_suffix("/README.md"))
                .is_some_and(|d| !d.contains('/'))
        })
        .collect();
    found.sort_unstable();
    found
}

pub fn exists(repo: &Repo, path: &str) -> bool {
    let bare = path.trim_end_matches('/');
    repo.files.contains(bare) || repo.folders.contains(bare)
}

pub fn stem(path: &str) -> &str {
    let name = path.rsplit_once('/').map_or(path, |(_, n)| n);
    name.strip_suffix(".md").unwrap_or(name)
}
