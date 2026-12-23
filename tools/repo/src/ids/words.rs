use super::{FAMILIES, Ids, TODAY_WORDS};
use crate::settings::Settings;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

fn kind_names(root: &Path, folder: &str) -> Vec<String> {
    let names = std::fs::read_dir(root.join(folder))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter_map(|n| n.strip_suffix(".md").map(str::to_owned))
        .filter(|n| n != "README");
    names.collect()
}

pub fn kinds(settings: &Settings, root: &Path) -> Vec<String> {
    let mut named = kind_names(root, settings.places.kinds_folder());
    if named.is_empty() {
        named.clone_from(&settings.tasks.kinds);
    }
    named.sort();
    named
}

static TASK_FILE_WORDS: Mutex<Vec<(PathBuf, Vec<String>)>> = Mutex::new(Vec::new());

fn words_in(root: &Path, folder: &str) -> Vec<String> {
    let mut words: Vec<String> = crate::filing::task_files_under(root, folder)
        .iter()
        .filter_map(|path| crate::filing::task_parts(path))
        .map(|(word, _)| word)
        .collect();
    words.sort();
    words.dedup();
    words
}

fn task_file_words(settings: &Settings, root: &Path) -> Vec<String> {
    let place = settings.places.tasks.trim_end_matches('/');
    let folder = root.join(place);
    let mut held = TASK_FILE_WORDS.lock().unwrap_or_else(|e| e.into_inner());
    let at = held.iter().position(|(f, _)| *f == folder);
    let words = match at {
        Some(i) => held[i].1.clone(),
        None => {
            let found = words_in(root, place);
            held.push((folder, found.clone()));
            found
        }
    };
    words
        .into_iter()
        .filter(|word| word.len() > 1 && !settings.ids.reserved.contains(word))
        .collect()
}

pub fn kind_words(settings: &Settings, root: &Path) -> Vec<String> {
    let today = TODAY_WORDS.iter().map(|(word, _)| (*word).to_owned());
    let mut all: Vec<String> = today
        .chain(kinds(settings, root))
        .chain(task_file_words(settings, root))
        .collect();
    all.sort();
    all.dedup();
    all
}

pub fn task_words(settings: &Settings, root: &Path) -> Vec<String> {
    let ids = Ids::new(settings, root);
    let letters = ids.letters.iter().map(|l| l.to_lowercase());
    let mut all: Vec<String> = letters.chain(ids.words).collect();
    all.sort();
    all.dedup();
    all
}

pub fn file_words(settings: &Settings, root: &Path) -> Vec<String> {
    let ids = Ids::new(settings, root);
    let letters = ids.letters.iter().map(|l| l.to_lowercase());
    let aliases = ids.aliases.iter().map(|(old, _)| old.to_lowercase());
    let families = FAMILIES.iter().map(|(w, _)| (*w).to_owned());
    let mut all: Vec<String> = letters
        .chain(aliases)
        .chain(families)
        .chain(ids.words)
        .collect();
    all.sort();
    all.dedup();
    all
}
