use crate::settings::Settings;
use std::path::Path;

mod index;
mod spell;
mod words;
use words::kind_words;
pub use words::{file_words, kinds, task_words};
#[cfg(test)]
mod tests;

const TODAY_WORDS: [(&str, &str); 3] = [("design", "D"), ("build", "B"), ("later", "L")];
const FAMILIES: [(&str, Family); 6] = [
    ("msg", Family::Msg),
    ("question", Family::Question),
    ("req", Family::Req),
    ("lesson", Family::Lesson),
    ("adr", Family::Adr),
    ("tadr", Family::Tadr),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Task,
    Question,
    Req,
    Lesson,
    Msg,
    Adr,
    Tadr,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Id {
    pub family: Family,
    pub word: String,
    pub day: String,
    pub n: u64,
    pub old: bool,
}

pub struct Ids {
    reserved: Vec<String>,
    aliases: Vec<(String, String)>,
    letters: Vec<String>,
    words: Vec<String>,
}

fn paired(x: &Id, y: &Id) -> bool {
    let (new, old) = if x.old { (y, x) } else { (x, y) };
    x.old != y.old && TODAY_WORDS.contains(&(new.word.as_str(), old.word.as_str()))
}

fn digits(text: &str) -> Option<u64> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

impl Ids {
    pub fn new(settings: &Settings, root: &Path) -> Self {
        let letters = &settings.tasks.milestones;
        let ids = &settings.ids;
        Ids {
            reserved: ids.reserved.clone(),
            aliases: ids
                .aliases
                .iter()
                .map(|(old, word)| (old.clone(), word.clone()))
                .collect(),
            letters: letters.iter().map(|m| m.prefix.clone()).collect(),
            words: kind_words(settings, root),
        }
    }

    fn numbered(family: Family, word: &str, tail: &str, old: bool) -> Option<Id> {
        let (day, number) = match family {
            Family::Msg => tail.split_once('-')?,
            _ => ("", tail),
        };
        let n = digits(number)?;
        let day_ok = family != Family::Msg || (day.len() == 8 && digits(day).is_some());
        let plain = (old && family == Family::Adr) || n.to_string() == number;
        (day_ok && plain).then(|| Id {
            family,
            word: word.to_owned(),
            day: day.to_owned(),
            n,
            old,
        })
    }

    pub fn parse(&self, text: &str) -> Option<Id> {
        let (head, tail) = text.split_once('-')?;
        let family_of = |word: &str| FAMILIES.iter().find(|(w, _)| *w == word).map(|(_, f)| *f);
        if let Some((_, word)) = self.aliases.iter().find(|(old, _)| old == head) {
            return Self::numbered(family_of(word)?, head, tail, true);
        }
        if let Some(family) = family_of(head) {
            return Self::numbered(family, head, tail, false);
        }
        let task = |old| Self::numbered(Family::Task, head, tail, old);
        if self.letters.iter().any(|l| l == head) {
            return task(true);
        }
        let known =
            self.words.iter().any(|w| w == head) && !self.reserved.iter().any(|w| w == head);
        known.then(|| task(false)).flatten()
    }

    pub fn signature(&self) -> String {
        let parts = [&self.reserved, &self.letters, &self.words];
        let aliases: Vec<String> = self
            .aliases
            .iter()
            .map(|(o, w)| format!("{o}={w}"))
            .collect();
        format!("{parts:?} {aliases:?}")
    }

    pub fn same(&self, a: &str, b: &str) -> bool {
        let (Some(x), Some(y)) = (self.parse(a), self.parse(b)) else {
            return a == b;
        };
        let kinds = x.family != Family::Task || x.word == y.word || paired(&x, &y);
        x.family == y.family && x.day == y.day && x.n == y.n && kinds
    }

    pub fn template_twin(&self, want: &str) -> Option<String> {
        let id = self.parse(want)?;
        (id.family == Family::Adr).then(|| format!("tadr-{}", id.n))
    }

    pub fn pick<T>(
        &self,
        want: &str,
        items: &[T],
        names: impl Fn(&T) -> (&str, &str),
    ) -> Result<Option<usize>, String> {
        let exact = |t: &T| {
            let (id, alias) = names(t);
            id == want || (!alias.is_empty() && alias == want)
        };
        if let Some(at) = items.iter().position(exact) {
            return Ok(Some(at));
        }
        let loose: Vec<usize> = (0..items.len())
            .filter(|&i| self.same(want, names(&items[i]).0))
            .collect();
        match loose[..] {
            [] => Ok(self
                .template_twin(want)
                .and_then(|twin| items.iter().position(|t| names(t).0 == twin))),
            [one] => Ok(Some(one)),
            _ => Err(format!(
                "{want} names more than one record; give the full ID"
            )),
        }
    }

    #[cfg(test)]
    pub fn standard() -> Self {
        let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
        Ids {
            reserved: FAMILIES.iter().map(|(w, _)| (*w).to_owned()).collect(),
            aliases: vec![
                pair("R", "msg"),
                pair("Q", "question"),
                pair("RQ", "req"),
                pair("LS", "lesson"),
                pair("ADR", "adr"),
            ],
            letters: ["D", "B", "L"].map(String::from).to_vec(),
            words: ["design", "build", "later", "feat"]
                .map(String::from)
                .to_vec(),
        }
    }
}
